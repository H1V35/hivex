---
title: HiveX purpose and product scope
status: accepted
created_at: 2026-10-01
updated_at: 2026-12-10
tags: [product, scope]
---

# HiveX product brief

This document records the owner's agreed product requirements. It owns HiveX's purpose, users, intended outcomes and scope. ADRs own consequential choices and their reasons; the [guide](guide.md) owns the installed command contract. The bundled project PRD is a starting template, not HiveX's product authority.

## Purpose and problem

Projects need a consistent way to work and retain influential decisions that code cannot explain: intent, domain language, constraints, trade-offs, conditions and exceptions. Those decisions must remain in the repository, accessible to later people and agents rather than depending on private conversation or vendor memory.

Reading every document for each task consumes context and tokens, while maintaining a second inferred interpretation can cost more than the retrieval it supports. HiveX exists to give projects a reusable workflow and focused access to reliable Markdown so implementing agents can recover settled decisions, avoid contradictions and work autonomously.

## Users and their needs

- **Agents implementing and reviewing project work** are the primary users. They need predictable CLI responses, exact source evidence, relevant dependencies and exceptions, explicit coverage, and guidance that works independently of their host model.
- **Project owners and maintainers** define intent and decisions, curate knowledge and evaluate changes. They need readable Markdown, useful history and inspectable retrieval without a separate knowledge service.
- **People working in an adopting project** need the same documentation map, conventions and applicable standards. They can read sources in an editor or use the CLI to locate passages and connections; the current interface is terminal and Markdown.

## Vision and intended outcomes

Make repository knowledge economical to find, trustworthy to inspect and practical to maintain alongside code. Reusable skills and templates establish a consistent foundation while allowing each project to retain its own product meaning, stack, scope and owner decisions.

An agent applies settled decisions autonomously. When context is insufficient, it expands through available documentation and tools before asking the owner about a consequential question that remains unresolved. HiveX assists that reasoning rather than approving it.

Success is assessed against the evidence needed for actual tasks: recover the relevant authority and its live conditions, follow indirect prerequisites and exceptions, distinguish history and partial replacement, and keep acceptance separate from implementation, verification and permission. Measure evidence recovered, context read, query latency and maintenance effort together. Reduced bytes or passing structural checks alone do not demonstrate correct implementation reasoning.

## Scope and non-goals

The accepted product scope includes:

- A project foundation covering purpose, domain language, decisions, guidelines, procedures and a concise agent entrypoint, completed from actual project evidence.
- Independent workflow capabilities for knowledge retrieval, design, documentation, implementation, review and Git, with applicable language templates. These are useful capabilities, not a compulsory sequence for every task.
- A project-local CLI for deterministic source discovery, lexical passage search, exact reading, authored relationship navigation and structural validation, with versions, bounds, continuation and historical scope visible.
- One current Markdown authority per topic and scope, reusable explicit relationships, preservation of useful history, and maintenance of affected knowledge alongside a change.

HiveX does not own the adopting project's product decisions, execution permissions or host-model configuration. It does not orchestrate development sessions, replace the responsible implementer/reviewer, infer semantic authority or guarantee that authored knowledge is complete and contradiction-free. Documentation records knowledge code cannot explain; it is not a parallel implementation manual.

The inferred graph and internal model-execution runtime are retired. Current retrieval makes no model calls and maintains no persistent knowledge database. The [runtime decision](adr/0010-practical-knowledge-assistance.md) owns the chosen retrieval/storage mechanisms and distribution constraints.

## Constraints and open decisions

Repository Markdown and Git retain durable knowledge. Compatible existing documentation layouts remain usable; recommended conventions and templates guide adoption without overwriting useful project-owned files or reclassifying historical decisions silently. Relationship syntax is deterministic, while authors and reviewers remain responsible for meaning and applicability.

Release executables currently support macOS (ARM64 and x86_64), Linux x86_64 and Windows x86_64. Its human interface is CLI JSON and readable Markdown. Additional platforms, presentation changes or retrieval accelerators require a useful need and appropriate verification; this brief grants no implementation or publication authorization for them.

The source workflow is implemented and behavior-tested. Version 0.8.0 was published on 2026-10-02; the [release record](https://github.com/H1V35/hivex/releases/tag/v0.8.0) identifies the exact verified artifact and its npm distribution. Version 0.12.0 replaces that npm package with prebuilt executables on GitHub Releases and a release pinned in each project's `hivex.json`. Version 0.13.0 adds extensions: repositories pinned in `hivex.json` whose skills and project files install over the foundation. Version 0.13.1 has the design, implementation and review skills apply the ponytail plugin where it is installed. Version 0.13.2 writes the product name as HiveX. Version 0.13.3 adds the baseline review, the checks when a part is completed and checked rules instead of remembered ones to the skills and templates. Version 0.14.0 keeps a section in each project's `AGENTS.md` stating which HiveX skill each kind of work loads, which `init` adds and `update` keeps current. Version 0.14.1 writes that section as Prettier formats Markdown, so formatting and `update` agree. Version 0.14.2 has the Git skill remove, when work closes, what the work left outside its worktree, and the runner template cap each runner's caches. Version 0.14.3 versions the managed skills as copies in `.claude/skills` too, so new worktrees and clones have them in Claude Code; `update` migrates the former links. Version 0.14.4 updates the bundled engineering template to specify Codex `gpt-6.2-sol` at `xhigh` effort for cross-vendor review of Claude implementations. Version 0.14.5 updates the dependencies, including the bundled SQLite through `rusqlite` 0.43, and keeps `granit-parser` on 2.1 so malformed metadata headers are still rejected. Version 0.15.0 has every agent recover what has been decided on its topic with HiveX before acting and list the rules it applies, in the skills and in the `AGENTS.md` section, and has reviews check the change against their own recovery. It adds `hivex hook`, which Claude Code and Codex can run to deny edits, agent launches, commits and pull requests until the session has recovered; `init` and `update` recommend registering it and never change host settings. Version 0.16.0 has the hook tell the agent too, and record without content, whenever it lets a call through because it cannot apply the rule, adds `hivex hook --failures` to read that record, and has reviews check that a pull request's list of decisions covers every area it touches. Version 0.16.1 reduces that record to appending its line and starting a new file at its limit. Version 0.16.2 gives each reviewer host its own command blocks in the review template and checks a later list of decisions against the reviewed merge base. Version 0.16.3 has a delta whose merge base moved also review the diff between heads and check what the new base brought in against the pull request's changes. Version 0.16.4 lets read-only helpers recover with verbatim quotes while the agent that decides rereads with `read` the rules it applies. Version 0.17.0 adds a locating search, which returns each match's coordinates, headings, a short excerpt and the kinds of authored relationship around it instead of its text, and a conditional `read` that answers `unchanged` without text for the version the caller holds; HiveX still keeps no state. Version 0.17.1 computes heading anchors with GitHub's rules, including Unicode punctuation, symbols, emoji and quoted or list headings, apart from the differences the Markdown reference states. Version 0.17.2 builds with the exact Rust release the owner uses and declares no minimum Rust version, so heading anchors no longer carry an exception for builds with an older Rust. Version 0.18.0 removes extensions: on 2026-12-09 the owner decided that HiveZ, their only user, becomes an independent copy of HiveX ([#282](https://github.com/H1V35/hivex/issues/282)). `init --extension`, the `extensions` key of `hivex.json`, the extension rules of the managed `.gitignore` and the `extensions` field of the init and update reports are gone. A `hivex.json` that still lists `extensions` fails with `INVALID_CONFIG`, and `init` and `update` then write nothing, so `update` does not silently remove the skills an extension installed ([guide](guide.md#update-a-project)). Once the field is gone, `update` removes those skills and restores any bundled skill an extension replaced, so a project that keeps one first copies it under a name HiveX does not manage. HiveX no longer reads or prunes the `.hivex/extensions/` cache, which can be deleted, and the [0.17.2 guide](https://github.com/H1V35/hivex/blob/v0.17.2/docs/guide.md#extensions) keeps their last contract. It also moves to `globset` 0.4.22, so a character class in a `hivex.json` pattern no longer matches `/`, `[[:name:]]` names a POSIX class and alternates nested more than 100 deep are invalid ([guide](guide.md#select-sources)). Version 0.18.1 has every agent give each wait a time limit and check that its work is advancing before giving its status, in the `hivex` skill, and has `hivex-implement` record residue where the project's tracker procedure says, which by default notes it on the issue. Installing a new version does not silently replace an adopting project's owner policy, and Compi migration is deferred until the owner chooses the next steps. Publication and adoption follow their own reviewed scope.

The [dated validation record](archive/validation/source-workflow-2026-10-01.md) provides bounded evidence-exposure cases and local measurements. Evaluation of complete agent tasks across projects and models remains distinct from those checks; no universal token-saving or semantic-quality claim is made.

## Relationships

- Depends on [Versioned source authority](adr/0001-versioned-project-knowledge.md): retrieval must identify inspectable sources and preserve their conditions and versions.
- Depends on [Selective documentary history](adr/0011-shared-knowledge-and-selective-history.md): replaced reasoning remains accessible without becoming current authority.
- Depends on [Project foundation](adr/0012-project-foundation-and-workflow.md): shared capabilities and conventions support consistent work without a mandatory orchestration pipeline.
