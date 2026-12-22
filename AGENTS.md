# HiveX

## Orientation

Use the [documentation map](docs/README.md) and relevant decisions to recover project intent. HiveX knowledge supports the responsible agent; use the installed interface and consult only the sources needed for the task.

## Development

Follow the [engineering guideline](docs/guidelines/engineering.md). Use the Rust release pinned in `rust-toolchain.toml` and Git 2.45 or newer; setup and verification commands are in [development guide](docs/guide.md#development). Work is issue-first in `H1V35/hivex` under the [tracker procedure](docs/procedures/issue-tracker.md), with coherent PRs and review under the owner's existing authorization.

The owner reserves the final merge decision for each PR. Agents prepare reviewed, passing PRs and do not merge without the owner's explicit approval for that specific PR.

## Project specifics

Agents talk with the owner in Peninsular Spanish (es-ES), without voseo. Code, identifiers, comments, branches and documentation are English. Tracker/PR text and commit messages are Spanish; Conventional Commit types/scopes remain English. A change of language applies forward: historical artifacts are not translated. Durable knowledge belongs in repository Markdown authorities.

<!-- hivex:skills -->

## HiveX skills

Every task loads the HiveX skills that match its work before starting, with no exception for small changes:

- Any change to what people see, a correction included, starts with `hivex-design`, its visual review criteria, the project's design guide and the platform's official interface guidelines for the parts involved. Its evidence notes the guidance followed and any deliberate departure.
- Code: `hivex-implement`. Documentation: `hivex-document`. Reviews: `hivex-review`. Tracker, Git, pull requests, CI and merges: `hivex-git`.
- Every task: `hivex`. Before acting, whether coordinating, briefing, implementing, reviewing, researching or answering, every agent recovers with it what has been decided on the topic and states in words the rules it applies, with document, line and the owner's date. Remembered or summarised context is not verified: recover again after a context summary. Read-only helpers, the independent reviewer's too where its harness allows, may search for it and return the passages verbatim with document, lines and version, never a summary; the agent rereads with `hivex read`, on the exact range, each rule it applies, cites or shows the owner. Every brief asks for that recovery and its list, a helper's for those passages; a pull request lists only the decisions specific to its change.

A task's instructions may add skills, never remove one. Delegated work follows this section, and its instructions refer to it instead of restating the skills.

`hivex update` replaces this section with the installed release's.

<!-- /hivex:skills -->
