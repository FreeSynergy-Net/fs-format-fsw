//! Rows of the flow file: the floors of the old short form, the reference table, the round trip.

use fs_format_fsw::{
    Action, Arg, FLOW_FORMAT, Flow, Next, Profile, WorkflowError, read_flow, write_flow,
};

const FLOW: &str = r#"format = "fsw/1"

[workflow]
name = "check-then-build"
profile = "process"
version = "1"
for = "fs-code"

[[step]]
id = "check"
call = "check:1@build"
actor = "seat"
gate = "confirmed"

[step.with]
repo = "folder"
packages = ["fs-a", "fs-b"]
kind = { ref = "input.kind" }

[[step]]
id = "decide"
then = "end"

[[step.switch]]
then = "build"

[step.switch.when]
test = "answer"
step = "check"
equals = "yes"

[[step.switch]]
then = "end"

[step.switch.when]
test = "field"
step = "check"
field = "errors"
equals = 0

[[step]]
id = "build"
call = "build:1@build"
then = "end"
"#;

fn refused(text: &str) -> WorkflowError {
    read_flow(text).expect_err("this flow must be refused")
}

fn with(replace_from: &str, to: &str) -> String {
    FLOW.replacen(replace_from, to, 1)
}

#[test]
fn a_flow_reads_and_writes_back_to_the_same_flow() {
    let flow = read_flow(FLOW).expect("the flow reads");
    assert_eq!(flow.profile, Profile::Process);
    assert_eq!(flow.steps.len(), 3);
    let again = read_flow(&write_flow(&flow).expect("it writes")).expect("what is written reads");
    assert_eq!(again, flow);
}

#[test]
fn a_reference_is_the_table_ref_and_reads_as_a_context_argument() {
    let flow = read_flow(FLOW).unwrap();
    let Action::Call(call) = &flow.steps[0].action else {
        panic!("a call step");
    };
    let reference = call
        .args()
        .iter()
        .find(|(name, _)| name.as_str() == "kind")
        .map(|(_, arg)| arg)
        .expect("the argument");
    assert!(matches!(reference, Arg::Context(_)));
}

#[test]
fn a_reference_with_other_keys_or_a_bad_body_is_refused() {
    for bad in [
        r#"kind = { ref = "input.kind", extra = "x" }"#,
        r#"kind = { ref = "subject" }"#,
        r#"kind = { ref = "input" }"#,
        "kind = { ref = 3 }",
        r#"kind = { other = "input.kind" }"#,
    ] {
        let text = with(r#"kind = { ref = "input.kind" }"#, bad);
        assert_eq!(
            refused(&text).problem(),
            &fs_format_fsw::Problem::RefTable,
            "{bad}"
        );
    }
}

#[test]
fn the_old_dollar_spelling_is_refused_in_a_flow_file() {
    let text = with(
        r#"kind = { ref = "input.kind" }"#,
        r#"kind = "${ .input.kind }""#,
    );
    assert!(refused(&text).to_string().contains("not well formed"));
}

#[test]
fn the_format_key_must_come_first_and_be_fsw_1() {
    assert!(read_flow(&FLOW.replacen(FLOW_FORMAT, "fsw/2", 1)).is_err());
    let moved = FLOW.replacen("format = \"fsw/1\"\n\n", "", 1);
    assert!(
        read_flow(&format!(
            "[workflow]\nname = \"x\"\nprofile = \"data\"\n{moved}"
        ))
        .is_err()
    );
}

#[test]
fn unknown_keys_are_refused() {
    assert!(read_flow(&with("version = \"1\"", "version = \"1\"\nextra = 1")).is_err());
    assert!(
        read_flow(&with(
            "gate = \"confirmed\"",
            "gate = \"confirmed\"\nwho = \"x\""
        ))
        .is_err()
    );
}

#[test]
fn the_profile_data_has_no_actor_and_no_gate() {
    let data = with("profile = \"process\"", "profile = \"data\"");
    assert_eq!(
        refused(&data).problem(),
        &fs_format_fsw::Problem::FlowKeyProfile
    );
    assert_eq!(
        refused(&with("profile = \"process\"", "profile = \"other\"")).problem(),
        &fs_format_fsw::Problem::FlowProfile
    );
}

#[test]
fn a_step_has_exactly_one_action() {
    let both = with(
        "[[step]]\nid = \"build\"",
        "[[step]]\nid = \"build\"\nswitch = []",
    );
    assert!(read_flow(&both).is_err());
    let none = FLOW.replace("call = \"build:1@build\"\n", "");
    assert!(read_flow(&none).is_err());
    let otherwise_on_call = with(
        "call = \"check:1@build\"",
        "call = \"check:1@build\"\notherwise = \"end\"",
    );
    assert_eq!(
        refused(&otherwise_on_call).problem(),
        &fs_format_fsw::Problem::FlowAction
    );
}

#[test]
fn ids_are_unique_and_every_then_names_a_step_or_end() {
    assert_eq!(
        refused(&with("id = \"build\"", "id = \"check\"")).problem(),
        &fs_format_fsw::Problem::FlowStepTwice
    );
    assert_eq!(
        refused(&with("then = \"build\"", "then = \"nowhere\"")).problem(),
        &fs_format_fsw::Problem::FlowThen
    );
}

#[test]
fn an_arm_needs_a_typed_when_of_a_test_that_exists() {
    assert_eq!(
        refused(&with("test = \"answer\"", "test = \"vibe\"")).problem(),
        &fs_format_fsw::Problem::FlowArm
    );
    assert_eq!(
        refused(&with("equals = \"yes\"", "equals = \"maybe\"")).problem(),
        &fs_format_fsw::Problem::FlowArm
    );
    assert_eq!(
        refused(&with("field = \"errors\"", "field = \"Errors\"")).problem(),
        &fs_format_fsw::Problem::FlowArm
    );
}

#[test]
fn a_flow_without_a_step_or_a_text_over_the_bound_is_refused() {
    assert!(
        read_flow("format = \"fsw/1\"\n\n[workflow]\nname = \"x\"\nprofile = \"data\"\n").is_err()
    );
    let long = format!("{FLOW}\n# {}", "x".repeat(1024 * 1024));
    assert!(read_flow(&long).is_err());
}

#[test]
fn what_is_written_names_the_format_first_and_keeps_the_order() {
    let flow: Flow = read_flow(FLOW).unwrap();
    let text = write_flow(&flow).unwrap();
    assert!(text.starts_with("format = \"fsw/1\"\n"));
    let ids: Vec<&str> = flow.steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["check", "decide", "build"]);
    assert_eq!(flow.steps[1].then, Some(Next::End));
}

#[test]
fn texts_of_the_header_and_of_a_step_are_bounded_and_clean() {
    for bad in [
        with("version = \"1\"", "version = \"\""),
        with(
            "version = \"1\"",
            &format!("version = \"{}\"", "v".repeat(200)),
        ),
        with("for = \"fs-code\"", "for = \"fs\\u202Ecode\""),
        with("actor = \"seat\"", "actor = \"se\\u0007at\""),
        with("gate = \"confirmed\"", "gate = \"\""),
    ] {
        assert_eq!(
            refused(&bad).problem(),
            &fs_format_fsw::Problem::FlowText,
            "{bad}"
        );
    }
}

#[test]
fn the_number_of_steps_and_arms_has_a_ceiling() {
    use std::fmt::Write;
    let mut text =
        String::from("format = \"fsw/1\"\n\n[workflow]\nname = \"x\"\nprofile = \"data\"\n");
    for n in 0..=fs_format_fsw::STEPS_MAX {
        write!(
            text,
            "\n[[step]]\nid = \"s{n}\"\ncall = \"check:1@build\"\n"
        )
        .unwrap();
    }
    assert_eq!(
        refused(&text).problem(),
        &fs_format_fsw::Problem::FlowTooMany
    );
    let mut arms = String::from(
        "format = \"fsw/1\"\n\n[workflow]\nname = \"x\"\nprofile = \"data\"\n\n[[step]]\nid = \"a\"\ncall = \"check:1@build\"\n\n[[step]]\nid = \"b\"\n",
    );
    for _ in 0..=fs_format_fsw::ARMS_MAX {
        arms.push_str("\n[[step.switch]]\nthen = \"end\"\n\n[step.switch.when]\ntest = \"answer\"\nstep = \"a\"\nequals = \"yes\"\n");
    }
    assert_eq!(
        refused(&arms).problem(),
        &fs_format_fsw::Problem::FlowTooMany
    );
}

#[test]
fn a_reference_to_a_step_that_is_not_in_the_flow_is_refused() {
    let text = with(
        r#"kind = { ref = "input.kind" }"#,
        r#"kind = { ref = "step.nowhere.errors" }"#,
    );
    assert_eq!(refused(&text).problem(), &fs_format_fsw::Problem::FlowRef);
    let known = with(
        r#"kind = { ref = "input.kind" }"#,
        r#"kind = { ref = "step.build.errors" }"#,
    );
    assert!(read_flow(&known).is_ok());
}

#[test]
fn the_flow_name_refuses_zero_width_and_bidi_characters_and_a_step_id_is_an_ascii_key() {
    let name = with("name = \"check-then-build\"", "name = \"check\\u200Bthen\"");
    assert_eq!(refused(&name).problem(), &fs_format_fsw::Problem::FlowName);
    let id = FLOW.replace("id = \"decide\"", "id = \"dec\\u202Eide\"");
    assert_eq!(refused(&id).problem(), &fs_format_fsw::Problem::FlowStepId);
    // A look-alike letter (Cyrillic a) or an upper-case letter is no step id: ids are reference targets.
    for bad in ["d\u{435}cide", "Decide", "1decide", "de cide"] {
        let text = FLOW.replace("id = \"decide\"", &format!("id = \"{bad}\""));
        assert_eq!(
            refused(&text).problem(),
            &fs_format_fsw::Problem::FlowStepId,
            "{bad}"
        );
    }
}
