//! Writing a [`Flow`] as a flow file.
//!
//! Pattern: Builder over the same keys the reader knows - the floors of [`Flow::check`] are checked first, so a file written here is
//! one the reader accepts, and `read_flow(write_flow(x)) == x` (the round-trip rows).

use fs_core_command::Param;
use toml::{Table, Value};

use crate::error::{Problem, WorkflowError};
use crate::flow::{Action, Arm, Flow, FlowStep, Next, When};
use crate::flow_read::FLOW_FORMAT;
use crate::{Arg, CallStep};

fn next_word(next: &Next) -> String {
    match next {
        Next::End => "end".to_owned(),
        Next::Goto(id) => id.clone(),
    }
}

fn arg_value(arg: &Arg) -> Result<Value, WorkflowError> {
    Ok(match arg {
        Arg::Literal(Param::Text(text)) => Value::String(text.clone()),
        Arg::Literal(Param::List(list)) => {
            Value::Array(list.items().iter().cloned().map(Value::String).collect())
        }
        Arg::Context(reference) => {
            let text = reference.text();
            let body = text.strip_prefix('.').unwrap_or(&text);
            if !(body.starts_with("input.") || body.starts_with("step.")) {
                return Err(WorkflowError::at(Problem::RefTable, body));
            }
            let mut table = Table::new();
            table.insert("ref".to_owned(), Value::String(body.to_owned()));
            Value::Table(table)
        }
    })
}

fn call_into(table: &mut Table, call: &CallStep) -> Result<(), WorkflowError> {
    let at = call.call();
    table.insert(
        "call".to_owned(),
        Value::String(format!("{}:{}@{}", at.word(), at.version(), at.module())),
    );
    if !call.args().is_empty() {
        let mut with = Table::new();
        for (name, arg) in call.args() {
            with.insert(name.as_str().to_owned(), arg_value(arg)?);
        }
        table.insert("with".to_owned(), Value::Table(with));
    }
    Ok(())
}

fn arm_value(arm: &Arm) -> Value {
    let mut when = Table::new();
    match &arm.when {
        When::Answer { step, equals } => {
            when.insert("test".to_owned(), Value::String("answer".to_owned()));
            when.insert("step".to_owned(), Value::String(step.clone()));
            when.insert("equals".to_owned(), Value::String(equals.word().to_owned()));
        }
        When::Field {
            step,
            field,
            equals,
        } => {
            when.insert("test".to_owned(), Value::String("field".to_owned()));
            when.insert("step".to_owned(), Value::String(step.clone()));
            when.insert("field".to_owned(), Value::String(field.clone()));
            when.insert("equals".to_owned(), Value::Integer(*equals));
        }
    }
    let mut table = Table::new();
    table.insert("when".to_owned(), Value::Table(when));
    table.insert("then".to_owned(), Value::String(next_word(&arm.then)));
    Value::Table(table)
}

fn step_value(step: &FlowStep) -> Result<Value, WorkflowError> {
    let mut table = Table::new();
    table.insert("id".to_owned(), Value::String(step.id.clone()));
    match &step.action {
        Action::Call(call) => call_into(&mut table, call)?,
        Action::Switch { arms, otherwise } => {
            table.insert(
                "switch".to_owned(),
                Value::Array(arms.iter().map(arm_value).collect()),
            );
            if let Some(next) = otherwise {
                table.insert("otherwise".to_owned(), Value::String(next_word(next)));
            }
        }
    }
    if let Some(next) = &step.then {
        table.insert("then".to_owned(), Value::String(next_word(next)));
    }
    for (key, value) in [("actor", &step.actor), ("gate", &step.gate)] {
        if let Some(text) = value {
            table.insert(key.to_owned(), Value::String(text.clone()));
        }
    }
    Ok(Value::Table(table))
}

/// The flow file of a flow: `format = "fsw/1"` first, then `[workflow]` and the `[[step]]`s in order.
///
/// # Errors
/// A [`WorkflowError`]: a floor of [`Flow::check`], or a reference that the file cannot spell (the subject).
pub fn write_flow(flow: &Flow) -> Result<String, WorkflowError> {
    flow.check()?;
    let mut head = Table::new();
    head.insert("name".to_owned(), Value::String(flow.name.clone()));
    head.insert(
        "profile".to_owned(),
        Value::String(flow.profile.word().to_owned()),
    );
    for (key, value) in [
        ("version", &flow.version),
        ("for", &flow.binding.program),
        ("kind", &flow.binding.kind),
        ("word", &flow.binding.word),
        ("variant", &flow.binding.variant),
    ] {
        if let Some(text) = value {
            head.insert(key.to_owned(), Value::String(text.clone()));
        }
    }
    let steps = flow
        .steps
        .iter()
        .map(step_value)
        .collect::<Result<Vec<_>, _>>()?;
    let mut file = Table::new();
    file.insert("workflow".to_owned(), Value::Table(head));
    file.insert("step".to_owned(), Value::Array(steps));
    let body = toml::to_string(&file).map_err(|_| WorkflowError::new(Problem::FlowFile))?;
    Ok(format!("format = \"{FLOW_FORMAT}\"\n\n{body}"))
}
