# Project instructions

## Orientation

Use HiveX to recover relevant decisions, dependencies and exceptions before proposing or changing behavior. The [documentation map](docs/README.md) identifies the Markdown authorities; consult the parts relevant to the task.

## Development

Follow the [engineering guideline](docs/guidelines/engineering.md) for implementation and review. Use the project's documented setup and verification commands, scoped to the affected work.

For issues, triage and pull requests, follow the [tracker procedure](docs/procedures/issue-tracker.md). Preserve decisions and authorizations already supplied by the owner.

## Project specifics

State the language of each kind of artifact: conversation with the owner, code with its identifiers and comments, branches, repository documentation, tracker text and commit messages. A change of language applies forward: historical artifacts are not translated.

<!-- hivex:skills -->

## HiveX skills

Every task loads the HiveX skill that matches its work before starting, with no exception for small changes:

- Any change to what people see, a correction included, starts with `hivex-design`, its visual review criteria, the project's design guide and the platform's official interface guidelines for the parts involved; its evidence notes the guidance followed and any deliberate departure.
- Code uses `hivex-implement`; documentation `hivex-document`; reviews `hivex-review`; tracker, Git, pull requests, CI and merges `hivex-git`; and every task `hivex` to recover its sources.
- Before acting, whether coordinating, briefing, implementing, reviewing, researching or answering, every agent recovers with `hivex` what has been decided on the topic and states in words the rules it applies, with document, line and the owner's date. Remembered or summarised context is not verified, so it recovers again after a context summary. Read-only helpers, the independent reviewer's too where its harness allows, may search for it and return the passages verbatim with document, lines and version, never a summary; it rereads with `hivex read`, on the exact range, the rules it applies, cites or shows the owner. Every brief asks for that recovery and its list, a helper's for those passages, and a pull request lists only the decisions specific to its change.
- Instructions for a particular task may add skills, never remove one. Delegated work follows this section, and its instructions refer to it instead of restating the skills.

HiveX maintains this section: `hivex update` replaces it with the installed release's.

<!-- /hivex:skills -->
