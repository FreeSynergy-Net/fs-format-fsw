# Checklist fs-format-fsw

1. The short form of a whole flow (C9 `short/*`: keys, parts, problem, read, write): read into generic `fs-core-value` values (a tree of kinds and fields), no plan type, no module dependency; round trip `parse(write(x)) == x`. Needs a value shape for a typed context reference in fs-core-value (card to C6).
2. The header: a flow file starts with `format = "fsw/1"`, read through `fs-format-toml` (one header rule, no second).
3. The swf reader (foreign YAML, import only), bounded: aliases refused or capped, depth, size, step count; unread parts to `unread_parts`, never run.
4. Case row `surfaces-workflow-step`: a step and the command line give the same Command bytes (the C9 pins in tests/steps.rs move with the code).
5. Repo-graph layer row, tool kit check, CI patch commit.
