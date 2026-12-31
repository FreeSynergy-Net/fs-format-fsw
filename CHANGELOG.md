# Changelog

## 0.1.0

- First version: `fs-format-fsw`, the FreeSynergy.Workflow format (AI-assisted by Claude Sonnet 5.5 and Claude Opus 5.5). Working version, only lightly tested, may change.
- The call step of a workflow (`function:version@namespace` with `with` arguments and typed context references) is read into the one `Command`; copied from the notation crate of the workflow module, which drops its copy at the release.
- The whole flow: `read_flow` and `write_flow` for the flow file `format = "fsw/1"` (header, steps, switch arms, `then`), as the package's own `Flow` tree; a step reuses the call step; a reference is the table `{ ref = "..." }`; the old `${ }` spelling is refused in a flow file. The header is read through `fs-format-toml`.
- The swf reader (foreign YAML, import only) is not part of this package.
