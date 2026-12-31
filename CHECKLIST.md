# Checklist fs-format-fsw

1. DONE: the short form of a whole flow as this package's own `Flow` tree (`read_flow`, `write_flow`, `Flow::check`): a step reuses the call step, a reference is the table `{ ref = "input.<name>" }` or `{ ref = "step.<id>.<field>" }`, round trip rows. STILL OPEN: the subject reference `{ ref = "subject" }` (refused by the closed grammar until the shape says otherwise); the module's adapter maps `Flow` to its plan and its old short reader and writer are deleted in the same wave.
2. DONE: the header `format = "fsw/1"` is the first key, read through `fs-format-toml` (one header rule).
3. The swf reader (foreign YAML, import only, bounded) does NOT belong here: it goes to the repo `fs-format-serverless-workflow`. Only this card moved; nothing of it is built here.
4. Case row `surfaces-workflow-step`: a step and the command line give the same Command bytes (the pins in tests/steps.rs move with the code).
5. Repo-graph layer row, tool kit check, CI patch commit.
6. Move, not copy: the readers in the workflow module (`fs-workflow-notation`) are deleted in the same wave this crate is released and the module switches; never two released readers.
7. A reference to a step must name an EARLIER step (today it must only name a step of the flow); decide with the runner's order rule and add the row.
