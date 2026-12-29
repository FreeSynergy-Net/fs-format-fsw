//! The step of a workflow as a notation of the one command.
//!
//! Pattern: Adapter (a step table to the one `Command`); the list rule is the one of `fs-format-target` (a list is an ordered
//! list of non-empty texts, `[]` is the empty list), so every notation gives the same bytes. References to the context are typed,
//! scanned in one place and resolved by the caller.

mod call;
mod context;
mod error;
mod flow;
mod flow_read;
mod flow_write;
mod read;

pub use call::CallText;
pub use context::scan_reference;
pub use error::{Problem, WorkflowError};
pub use flow::{
    ARMS_MAX, Action, Answer, Arm, Binding, FIELD_MAX, Flow, FlowStep, NAME_MAX, Next, Profile,
    STEPS_MAX, When,
};
pub use flow_read::{FLOW_FORMAT, read_flow};
pub use flow_write::write_flow;
pub use read::{Arg, CallStep, STEP_MAX, read_call_step};

/// The name of this format in a refusal (`workflow-syntax`).
pub const FORMAT_NAME: &str = "workflow";
