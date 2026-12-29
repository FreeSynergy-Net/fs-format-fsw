//! Reading a flow file (`format = "fsw/1"` first, through the one TOML reader) into a [`Flow`].
//!
//! Pattern: Interpreter over a strict typed shape - the TOML reader refuses an unknown key and a wrong type as a whole; the floors
//! are then checked once by [`Flow::check`], so what is read and what is written obey the same rules.

use fs_format_toml::parse_toml;
use serde::Deserialize;

use crate::CallStep;
use crate::error::{Problem, WorkflowError};
use crate::flow::{Action, Answer, Arm, Binding, Flow, FlowStep, Next, Profile, STEPS_MAX, When};

/// The format key of the first line.
pub const FLOW_FORMAT: &str = "fsw/1";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFile {
    #[allow(dead_code, reason = "checked by the reader")]
    format: String,
    workflow: RawHead,
    #[serde(default)]
    step: Vec<RawStep>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawHead {
    name: String,
    profile: String,
    version: Option<String>,
    #[serde(rename = "for")]
    program: Option<String>,
    kind: Option<String>,
    word: Option<String>,
    variant: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStep {
    id: String,
    call: Option<String>,
    with: Option<toml::Table>,
    switch: Option<Vec<RawArm>>,
    otherwise: Option<String>,
    then: Option<String>,
    actor: Option<String>,
    gate: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawArm {
    when: RawWhen,
    then: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWhen {
    test: String,
    step: String,
    field: Option<String>,
    equals: toml::Value,
}

fn next_of(word: &str) -> Next {
    if word == "end" {
        Next::End
    } else {
        Next::Goto(word.to_owned())
    }
}

fn arm_of(raw: RawArm, place: &str) -> Result<Arm, WorkflowError> {
    let fault = || WorkflowError::at(Problem::FlowArm, place);
    let RawWhen {
        test,
        step,
        field,
        equals,
    } = raw.when;
    let when = match (test.as_str(), field) {
        ("answer", None) => When::Answer {
            step,
            equals: equals.as_str().and_then(Answer::parse).ok_or_else(fault)?,
        },
        ("field", Some(field)) => When::Field {
            step,
            field,
            equals: equals.as_integer().ok_or_else(fault)?,
        },
        _ => return Err(fault()),
    };
    Ok(Arm {
        when,
        then: next_of(&raw.then),
    })
}

fn step_of(raw: RawStep) -> Result<FlowStep, WorkflowError> {
    let place = raw.id.clone();
    let action = match (raw.call, raw.switch) {
        (Some(call), None) if raw.otherwise.is_none() => {
            Action::Call(CallStep::from_flow(&call, raw.with.as_ref())?)
        }
        (None, Some(arms)) if raw.with.is_none() => Action::Switch {
            arms: arms
                .into_iter()
                .map(|arm| arm_of(arm, &place))
                .collect::<Result<_, _>>()?,
            otherwise: raw.otherwise.as_deref().map(next_of),
        },
        _ => return Err(WorkflowError::at(Problem::FlowAction, &place)),
    };
    Ok(FlowStep {
        id: raw.id,
        action,
        then: raw.then.as_deref().map(next_of),
        actor: raw.actor,
        gate: raw.gate,
    })
}

/// Reads a flow file.
///
/// # Errors
/// A [`WorkflowError`]: the file does not start with `format = "fsw/1"`, an unknown key, a missing key or a wrong type
/// ([`Problem::FlowFile`]), a profile that does not exist, a step that is not exactly a call or a switch, a reference that is not
/// `{ ref = "input.<name>" }` or `{ ref = "step.<id>.<field>" }`, and every floor of [`Flow::check`].
pub fn read_flow(text: &str) -> Result<Flow, WorkflowError> {
    let file: RawFile =
        parse_toml(text, FLOW_FORMAT).map_err(|_| WorkflowError::new(Problem::FlowFile))?;
    if file.step.len() > STEPS_MAX {
        return Err(WorkflowError::new(Problem::FlowTooMany));
    }
    let profile = match file.workflow.profile.as_str() {
        "data" => Profile::Data,
        "process" => Profile::Process,
        other => return Err(WorkflowError::at(Problem::FlowProfile, other)),
    };
    let head = file.workflow;
    let flow = Flow {
        name: head.name,
        profile,
        version: head.version,
        binding: Binding {
            program: head.program,
            kind: head.kind,
            word: head.word,
            variant: head.variant,
        },
        steps: file
            .step
            .into_iter()
            .map(step_of)
            .collect::<Result<_, _>>()?,
    };
    flow.check()?;
    Ok(flow)
}
