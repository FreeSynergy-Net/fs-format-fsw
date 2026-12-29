//! The whole flow of the short form: the file `format = "fsw/1"`, its header and its steps, as plain values of this package.
//!
//! Pattern: Value Object tree - no plan type and no module dependency: the module's adapter maps this tree to its own plan. A step
//! REUSES the call step of this package (one step shape, one scanner of the call text); the rest is closed data: ids, `then`, the
//! arms of a `switch`.

use std::collections::BTreeSet;

use crate::error::{Problem, WorkflowError, is_unsafe};
use crate::{Arg, CallStep};
use fs_core_value::ContextRef;

/// The longest id of a step or name of a flow, in characters.
pub const NAME_MAX: usize = 128;
/// The most steps of one flow (compiled; a setting may only lower it).
pub const STEPS_MAX: usize = 1000;
/// The most arms of one switch (compiled; a setting may only lower it).
pub const ARMS_MAX: usize = 64;
/// The longest name of a field in a test, in bytes.
pub const FIELD_MAX: usize = 64;

/// The profile of a flow: what the file may say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    /// A shipped workflow file: a step never says who does it or behind which gate.
    Data,
    /// A flow of the pipes: a step may describe its `actor` and `gate` (descriptions, never a permit).
    Process,
}

impl Profile {
    /// The word of the file.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Data => "data",
            Self::Process => "process",
        }
    }
}

/// Where a step goes next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    /// The flow ends.
    End,
    /// The step with this id.
    Goto(String),
}

/// An answer a step can give.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Yes.
    Yes,
    /// No.
    No,
    /// Open.
    Open,
}

impl Answer {
    /// The word of the file.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Yes => "yes",
            Self::No => "no",
            Self::Open => "open",
        }
    }

    pub(crate) fn parse(word: &str) -> Option<Self> {
        [Self::Yes, Self::No, Self::Open]
            .into_iter()
            .find(|a| a.word() == word)
    }
}

/// The typed condition of an arm.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum When {
    /// The step answered this.
    Answer {
        /// The step asked.
        step: String,
        /// The answer wanted.
        equals: Answer,
    },
    /// A whole-number field of the answer of a step equals a number.
    Field {
        /// The step asked.
        step: String,
        /// The field (lower case, digits, `-`, `_`).
        field: String,
        /// The number wanted.
        equals: i64,
    },
}

/// One arm of a switch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arm {
    /// The condition.
    pub when: When,
    /// Where it goes.
    pub then: Next,
}

/// What a step does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Calls a word of a module.
    Call(CallStep),
    /// Goes to the first arm that holds, else `otherwise`.
    Switch {
        /// The arms in the order written.
        arms: Vec<Arm>,
        /// Where it goes when no arm holds.
        otherwise: Option<Next>,
    },
}

/// One step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowStep {
    /// Its id, unique in the flow.
    pub id: String,
    /// What it does.
    pub action: Action,
    /// Where it goes next (none: the next in order).
    pub then: Option<Next>,
    /// Who does it (profile `process` only; a description, never a permit).
    pub actor: Option<String>,
    /// Behind which gate (profile `process` only; a description, never a permit).
    pub gate: Option<String>,
}

/// What a flow is bound to: the program, the object kind, the word and the variant (all optional).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Binding {
    /// `for`: the program.
    pub program: Option<String>,
    /// The object kind.
    pub kind: Option<String>,
    /// The word.
    pub word: Option<String>,
    /// The variant.
    pub variant: Option<String>,
}

/// A whole flow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flow {
    /// Its name.
    pub name: String,
    /// What the file may say.
    pub profile: Profile,
    /// The version of the flow text, as written (a header fact).
    pub version: Option<String>,
    /// What it is bound to.
    pub binding: Binding,
    /// The steps in the order written.
    pub steps: Vec<FlowStep>,
}

fn name_ok(text: &str) -> bool {
    !text.is_empty() && text.chars().count() <= NAME_MAX && !text.chars().any(char::is_control)
}

/// A header text, an actor or a gate: not empty, bounded, and no control, zero-width or bidirectional character.
fn text_ok(text: &str) -> bool {
    name_ok(text) && !text.chars().any(is_unsafe)
}

fn field_ok(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        && text.len() <= FIELD_MAX
}

impl Flow {
    /// The floors of a flow, the same for what is read and what is written: names and ids are names, an id is there once, every
    /// `then`, `otherwise` and `step` of a test names a step of the flow (or is `end`), the profile `data` has no actor and no gate,
    /// a flow has at least one step.
    ///
    /// # Errors
    /// A [`WorkflowError`] naming the first fault and its place.
    pub fn check(&self) -> Result<(), WorkflowError> {
        if self.steps.len() > STEPS_MAX
            || self
                .steps
                .iter()
                .any(|s| matches!(&s.action, Action::Switch { arms, .. } if arms.len() > ARMS_MAX))
        {
            return Err(WorkflowError::new(Problem::FlowTooMany));
        }
        if !text_ok(&self.name) {
            return Err(WorkflowError::at(Problem::FlowName, &self.name));
        }
        if self.steps.is_empty() {
            return Err(WorkflowError::new(Problem::FlowNoStep));
        }
        for text in [
            &self.version,
            &self.binding.program,
            &self.binding.kind,
            &self.binding.word,
            &self.binding.variant,
        ]
        .into_iter()
        .flatten()
        {
            if !text_ok(text) {
                return Err(WorkflowError::at(Problem::FlowText, text));
            }
        }
        let mut ids = BTreeSet::new();
        for step in &self.steps {
            if !field_ok(&step.id) {
                return Err(WorkflowError::at(Problem::FlowStepId, &step.id));
            }
            if !ids.insert(step.id.as_str()) {
                return Err(WorkflowError::at(Problem::FlowStepTwice, &step.id));
            }
        }
        let goes = |next: &Next, place: &str| match next {
            Next::End => Ok(()),
            Next::Goto(id) if ids.contains(id.as_str()) => Ok(()),
            Next::Goto(_) => Err(WorkflowError::at(Problem::FlowThen, place)),
        };
        for step in &self.steps {
            if self.profile == Profile::Data && (step.actor.is_some() || step.gate.is_some()) {
                return Err(WorkflowError::at(Problem::FlowKeyProfile, &step.id));
            }
            for text in [&step.actor, &step.gate].into_iter().flatten() {
                if !text_ok(text) {
                    return Err(WorkflowError::at(Problem::FlowText, &step.id));
                }
            }
            if let Some(next) = &step.then {
                goes(next, &step.id)?;
            }
            if let Action::Call(call) = &step.action {
                for (name, arg) in call.args() {
                    if let Arg::Context(ContextRef::Step { step: asked, .. }) = arg
                        && !ids.contains(asked.to_string().as_str())
                    {
                        return Err(WorkflowError::at(Problem::FlowRef, name.as_str()));
                    }
                }
            }
            if let Action::Switch { arms, otherwise } = &step.action {
                for arm in arms {
                    let (asked, field_fault) = match &arm.when {
                        When::Answer { step, .. } => (step, false),
                        When::Field { step, field, .. } => (step, !field_ok(field)),
                    };
                    if field_fault || !ids.contains(asked.as_str()) {
                        return Err(WorkflowError::at(Problem::FlowArm, &step.id));
                    }
                    goes(&arm.then, &step.id)?;
                }
                if let Some(next) = otherwise {
                    goes(next, &step.id)?;
                }
            }
        }
        Ok(())
    }
}
