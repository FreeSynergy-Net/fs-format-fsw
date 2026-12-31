//! What can be wrong with a step.
//!
//! Pattern: Value Object (a closed list of faults, each with the failing place when there is one; the refusal text is derived from
//! it, not written by hand).

use std::fmt;

use fs_core_command::{CommandError, FormatName, Refusal, RefusalCode};

use crate::FORMAT_NAME;

/// The longest piece of an offending place kept in a refusal, in bytes.
const PLACE_MAX: usize = 64;

/// A character that must not reach a log or a terminal through a refusal: a control character, or a zero-width or bidirectional format character.
pub(crate) fn is_unsafe(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2028}' | '\u{2029}' | '\u{061C}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}')
}

/// One fault of a step.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// The step text is longer than [`crate::STEP_MAX`].
    StepTooLong,
    /// The text is not one TOML table (also: a key given twice).
    NotToml,
    /// A key of the step that this reader does not know.
    KeyUnknown,
    /// The step has no `call`.
    NoCall,
    /// `call` is not a text.
    CallNotText,
    /// `call` is not `function:version@namespace`.
    CallForm,
    /// The function of the call is not a command word.
    CallWord,
    /// The namespace of the call is not a module name.
    CallModule,
    /// The version of the call is empty, too long, or holds a space or a control character.
    CallVersion,
    /// `with` is not a table.
    WithNotTable,
    /// A name in `with` is not a parameter name.
    ParamName,
    /// An argument is neither a text nor a list of texts.
    NotTextOrList,
    /// A list holds an item that is no text.
    ListItemNotText,
    /// A reference to the context that the caller could not resolve.
    ContextUnresolved,
    /// A reference to the context that is not `${ $context.<step>.<field> }`.
    ContextForm,
    /// A table in an argument position that is no reference: more keys than `ref`, a `ref` that is no text, or a body that is not
    /// `input.<name>` or `step.<id>.<field>`.
    RefTable,
    /// The flow file does not fit its shape (no `format = "fsw/1"` first, an unknown key, a missing key, a wrong type, too long).
    FlowFile,
    /// The profile of the flow is neither `data` nor `process`.
    FlowProfile,
    /// `actor` or `gate` in a flow of the profile `data`.
    FlowKeyProfile,
    /// The name of the flow or the id of a step is no name.
    FlowName,
    /// A step id that is no ASCII key (lower case, digits, `-`, `_`): it is a reference target, so no look-alike letters.
    FlowStepId,
    /// A step id used twice.
    FlowStepTwice,
    /// A step without exactly one action key (`call` or `switch`), or `otherwise` on a `call`.
    FlowAction,
    /// A `then` or `otherwise` that names no step of the flow (and is not `end`).
    FlowThen,
    /// An arm without a typed `when`, a test that does not exist, or a `when` that is not well formed.
    FlowArm,
    /// The flow has no step.
    FlowNoStep,
    /// More steps in the flow, or more arms in a switch, than the compiled ceiling.
    FlowTooMany,
    /// A text of the header, an actor or a gate that is empty, too long, or holds a control, zero-width or bidirectional character.
    FlowText,
    /// A reference to a step that is no step of the flow.
    FlowRef,
    /// The command refuses what was read (an empty item, a bound, a name twice).
    Command(CommandError),
}

/// A refused step: the fault and, where it applies, the place it happened in (a key or an argument name).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkflowError {
    problem: Problem,
    place: Option<String>,
}

impl WorkflowError {
    pub(crate) const fn new(problem: Problem) -> Self {
        Self {
            problem,
            place: None,
        }
    }

    pub(crate) fn at(problem: Problem, place: &str) -> Self {
        // The place is text from the file: a control or bidi-format character would reach a log or a terminal through the refusal, so it becomes `?`.
        let clean: String = place
            .chars()
            .map(|c| if is_unsafe(c) { '?' } else { c })
            .collect();
        let cut = clean
            .char_indices()
            .map(|(at, c)| at + c.len_utf8())
            .take_while(|end| *end <= PLACE_MAX)
            .last()
            .unwrap_or(0);
        Self {
            problem,
            place: (!clean.is_empty()).then(|| clean[..cut].to_owned()),
        }
    }

    pub(crate) fn command(error: CommandError, place: &str) -> Self {
        Self::at(Problem::Command(error), place)
    }

    /// The fault.
    #[must_use]
    pub const fn problem(&self) -> &Problem {
        &self.problem
    }

    /// The key or the argument it failed in, when there is one.
    #[must_use]
    pub fn place(&self) -> Option<&str> {
        self.place.as_deref()
    }

    /// The refusal `workflow-syntax` with the failing place as its detail.
    ///
    /// # Panics
    /// Never: the format name is a fixed kebab word.
    #[must_use]
    pub fn refusal(&self) -> Refusal {
        let format = FormatName::parse(FORMAT_NAME).expect("a kebab format name");
        Refusal {
            code: RefusalCode::FormatSyntax(format),
            detail: Some(self.to_string()),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StepTooLong => f.write_str("the step is too long"),
            Self::NotToml => f.write_str("the step is not one TOML table"),
            Self::KeyUnknown => f.write_str("unknown key"),
            Self::NoCall => f.write_str("the step has no call"),
            Self::CallNotText => f.write_str("the call is not a text"),
            Self::CallForm => f.write_str("the call is not function:version@namespace"),
            Self::CallWord => f.write_str("the function of the call is no command word"),
            Self::CallModule => f.write_str("the namespace of the call is no module name"),
            Self::CallVersion => f.write_str("the version of the call"),
            Self::WithNotTable => f.write_str("`with` is not a table"),
            Self::ParamName => f.write_str("parameter name"),
            Self::NotTextOrList => f.write_str("an argument is neither a text nor a list of texts"),
            Self::ListItemNotText => f.write_str("a list item is not a text"),
            Self::ContextUnresolved => f.write_str("a reference to the context is not resolved"),
            Self::ContextForm => f.write_str("a reference to the context is not well formed"),
            Self::RefTable => f.write_str("a reference is written { ref = \"input.<name>\" } or { ref = \"step.<id>.<field>\" } and nothing else"),
            Self::FlowFile => f.write_str("the file is no flow of the format fsw/1"),
            Self::FlowProfile => f.write_str("the profile does not exist (data, process)"),
            Self::FlowKeyProfile => f.write_str("`actor` and `gate` belong to the profile process"),
            Self::FlowName => f.write_str("a name or an id"),
            Self::FlowStepId => f.write_str("a step id is a lower case ASCII key"),
            Self::FlowStepTwice => f.write_str("a step id is there twice"),
            Self::FlowAction => f.write_str("exactly one action key (call or switch) is needed, and `otherwise` belongs to a switch"),
            Self::FlowThen => f.write_str("names no step of this flow"),
            Self::FlowArm => f.write_str("an arm needs a typed `when` of a test that exists (answer, field)"),
            Self::FlowNoStep => f.write_str("the flow has no step"),
            Self::FlowTooMany => f.write_str("more steps or arms than the ceiling"),
            Self::FlowText => f.write_str("a text of the flow is empty, too long or holds an unsafe character"),
            Self::FlowRef => f.write_str("a reference names no step of this flow"),
            Self::Command(error) => error.fmt(f),
        }
    }
}

impl fmt::Display for WorkflowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.problem.fmt(f)?;
        match &self.place {
            Some(place) => write!(f, " (`{place}`)"),
            None => Ok(()),
        }
    }
}

impl std::error::Error for WorkflowError {}
