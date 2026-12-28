# Checklist fs-format-fsw

1. The short form of a whole flow (`short/*` of the workflow module: keys, parts, problem, read, write): read into generic `fs-core-value` values (a tree of kinds and fields), no plan type, no module dependency; round trip `parse(write(x)) == x`. Needs a value shape for a typed context reference in fs-core-value.
2. The header (A1 K1, before the first tag): a flow file starts with `format = "fsw/1"`, read through `fs-format-toml` (one header rule, no second).
3. The swf reader (foreign YAML, import only, bounded) does NOT belong here: it goes to the repo `fs-format-serverless-workflow` (A1 row, M2). Only this card moved; nothing of it is built here.
4. Case row `surfaces-workflow-step`: a step and the command line give the same Command bytes (the pins in tests/steps.rs move with the code).
5. Repo-graph layer row, tool kit check, CI patch commit.
6. Move, not copy (A1 M1): the readers in the workflow module (`fs-workflow-notation`) are deleted in the same wave this crate is released and the module switches; never two released readers.
