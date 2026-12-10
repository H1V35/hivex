---
title: Engineering workflow
status: accepted
created_at: 2026-09-13
updated_at: 2026-12-10
tags: [engineering, quality, workflow]
---

# Engineering workflow

HiveX is a Rust CLI, migrated under [#80](https://github.com/H1V35/hivex/issues/80) and [ADR 0010](../archive/adr/0010-practical-knowledge-assistance.md#rust-migration-80). Public CLI tests protect the current source contract; fixed legacy fixtures verify that retained state remains unchanged without executing the retired runtime. Modules group behavior by domain responsibility and hide internal details behind small interfaces. Do not add a second development-session orchestrator or require an adopting project's layout, tracker or product packages. Codex, Git/GitHub and CI coordinate work.

Skills provide task knowledge and judgment. The host harness handles agent coordination, effective model/effort configuration, execution permissions and process/session lifecycle. Project Markdown owns workflow policy; HiveX's CLI owns deterministic source retrieval and explicit coverage. Keep these responsibilities distinct rather than duplicating harness mechanics in each skill, as recorded in [ADR 0012](../adr/0012-project-foundation-and-workflow.md#keep-capabilities-focused). The optional `hivex hook` gives the harness a hook that enforces the recovery rule; the project registers it in the host's settings, which HiveX only reads ([ADR 0012](../adr/0012-project-foundation-and-workflow.md#amendment-owner-2026-11-26-recover-before-acting)). HiveX registers it for Claude Code in `.claude/settings.json` and for Codex in `.codex/hooks.json` (owner, 2026-12-10, [#287](https://github.com/H1V35/hivex/issues/287)).

## Development and verification

Work is issue-first in `H1V35/hivex`. Use design, documentation, implementation, review and Git as capabilities selected for the task. Resolve open decisions through discovery or a grill, and create additional specs or execution tickets when they help define or divide work. A defined change can proceed directly to implementation and review. Reuse settled scope instead of reopening an interview. The owning repository carries the execution ticket; a cross-repository parent supplies context and coordination, not a substitute for native tracking.

Resolve the existing spec/ticket before changing code and link the PR and verification to it. Absorb review findings into the appropriate existing ticket whenever its scope permits. Open a separate issue only when strictly necessary to preserve independently actionable work, and record why it cannot be absorbed. Read-only retrieval does not need a new ticket. Specs and tickets track work and acceptance; resulting durable decisions also enter their repository authority.

Use an existing issue for an already tracked requirement. Create a branch from the current remote main, keep each PR to one coherent change and preserve commit history when merging. Never push directly to main or force-push a shared branch. Apply review findings before acceptance; an invalid review can be rerun, while an adverse finding must be resolved on its merits. The owner reserves the final merge decision for each PR. Agents prepare reviewed, passing PRs and stop before integration unless the owner explicitly approves that specific PR; a general implementation GO is not continuing merge authorization.

<a id="independent-review"></a>
Use one independent review by default, covering scope, correctness and standards; add another when concrete risk or findings justify it. Reviewers follow `hivex-review` and the foundation's [independent review procedure](../../skills/hivex/assets/project/docs/procedures/independent-review.md), which this repository applies to itself: a read-only session that never saw the implementation, preferably from a different vendor. When Claude implements, review with Codex `gpt-6.2-sol` at `xhigh` effort; when Codex or another OpenAI model implements, review with Claude Code `claude-opus-5-5` at `xhigh` effort; when no other vendor is available, use the implementer's vendor in a new isolated session and state it in the review record. Confirm the effective profile in the reviewer's own session as the procedure describes, and record the review on the pull request. Do not substitute the cheaper knowledge model for code review. Routine implementation subtasks may use an explicitly authorized cheaper model. HiveX source retrieval does not configure or invoke a knowledge model.

Choose verification for the affected surfaces. Code changes require typechecking, lint, formatting and relevant behavior tests; documentation-only changes need formatting and checks of affected references or declared sources. Record the exact revision and the checks actually completed. A later change invalidates the affected results. Do not claim an omitted, interrupted or truncated check passed.

GitHub Actions runs Quality on ephemeral GitHub-hosted `macos-15`, `ubuntu-latest` and `windows-latest` runners; a final `quality` job, which the `main` ruleset requires, passes only when every platform passed. The owner approved retiring the personal Mac runner in preparation for public contributions. PRs receive read-only repository permissions and no stored credentials or publishing secrets. Do not reconnect a personal workstation or introduce a `pull_request_target` checkout of untrusted code. A queued, skipped or interrupted run is not a pass. Local verification remains required when CI is unavailable. See the [CI procedure](../procedures/self-hosted-runners.md) for the execution boundary and checks.

Use Cargo with the committed lockfile for the runtime, development tools and tests. HiveX develops itself with what it tells adopting projects (owner, 2026-12-10, [#283](https://github.com/H1V35/hivex/issues/283#issuecomment-7569344595)), so a new dependency passes the foundation's [dependency admission](../../skills/hivex/assets/project/docs/guidelines/engineering.md#new-dependencies). `Cargo.toml` pins every direct dependency exactly, and the [Rust quality standard](rust-quality.md#dependencies) names the code the current ones run at build time and their exception. Dependabot proposes grouped weekly Cargo updates and GitHub Actions updates as pull requests, keeping the exact pins and the actions' commit SHAs; its `cooldown` holds a scheduled version update until the release is seven days old. They pass the same `quality` check, and their review checks each transitive dependency or build-time code they add against the admission rule. A security update, which the cooldown does not hold, records the release's age or the rule's temporary exception before merge. They remain subject to the owner's merge decision. The Rust release pinned in `rust-toolchain.toml`, two-space rustfmt, Clippy all + pedantic with warnings denied, source-quality and domain-dependency gates, and behavioral checks form the development gate. The [Rust quality standard](rust-quality.md) defines their scope, thresholds and analyzer limits. TypeScript, JavaScript and Bun are retired from HiveX development under the owner's clarification of [#80](https://github.com/H1V35/hivex/issues/80).

Follow [ADR 0013](../adr/0013-domain-modules-and-execution-integrations.md) for the modular monolith. Documents own source selection, parsing, coordinates, lexical search and authored relationships; foundation owns safe missing-file preparation, project updates and ponytail plugin installation; CLI composes those operations and owns argument parsing/output. Documents and foundation cannot import each other or CLI. Shared errors and compatible Markdown utilities remain small. The [Rust quality standard](rust-quality.md#domain-boundaries) records the permitted dependency matrix. Public CLI tests exercise the compiled executable; fixed legacy bytes verify preservation, without retaining graph/model behavior or a synthetic app-server.

The owner-approved [Rust quality standard](rust-quality.md), adopted under [#115](https://github.com/H1V35/hivex/issues/115), replaces the earlier instruction against adopting Rust thresholds. It uses maintained Rust tools and explicit project preferences, without claiming equivalence to ESLint or to the TypeScript template. The optional TypeScript documentation template remains applicable to adopting TypeScript projects; it does not configure HiveX development. Repository Markdown remains human-maintained authority. Check changed links, commands and scope without retaining a JavaScript formatter solely for documentation.

The tag-triggered Release workflow builds and publishes the release archives; the Rust development utility only writes their license notices. Publication is a separate release step, not a prerequisite for building or testing from source.

## Tests protect behavior

Choose tests for value and risk, prioritizing critical flows, stable rules and demonstrated regressions. TDD is optional and reserved for critical flows whose behavior is sufficiently defined; explore unresolved behavior before committing its assumptions to tests. Do not require a test for every function, component, wrapper or line. A test must identify a supported behavior, meaningful invariant or regression it protects. Prefer the caller's observable interface and results that survive an internal refactor.

Mocks, call counts, ordering and exact bytes are not automatically wrong. They can protect an external protocol, idempotency, a query budget or faithful source reproduction. Their justification must be the contract, not the current arrangement of internal helpers. Expected results must be independent examples, not the implementation's own calculation repeated in the test.

Review existing tests as retain, rewrite, consolidate or remove. Remove tests for retired behavior with that behavior; preserve still-needed guarantees at the replacement's actual interface. Do not port a legacy battery mechanically, chase a test-count target or retain duplicate suites indefinitely.

## Files and runtime data have a lifecycle

Create a source file for a meaningful responsibility and a document for a distinct authoritative purpose. Do not create files for every helper, task, turn, attempt or handoff merely to satisfy a layout convention or a lint threshold.

Before introducing persistent state, define its purpose, location, owner and retention. Prefer a small project-local data store to an unbounded tree of per-event files. Fewer filenames alone do not bound data growth: cached data, run history and diagnostics also need size/count/age limits and cleanup behavior.

Normal read-only queries should leave no per-query artifacts. Clean up owned temporary resources on ordinary completion and handled failures. Interrupted work must remain recoverable without being silently retried or discarded. Export diagnostic bundles when needed rather than automatically writing a new report for every successful step. Retention must preserve the accepted state and the evidence needed by supported historical/recovery operations; it must not invent a successful cleanup.

## Documentation is maintained authority

Code must be self-explanatory through clear names, structure and behavior. Repository Markdown is the source of truth for intent, constraints, decisions and reasons that code cannot explain. Do not write a parallel implementation manual or use documentation to compensate for unclear code. Accepted source history and Markdown retain authority; caches, model output and search hits do not. An accepted status alone does not settle amendments, exceptions or contradictions. Keep unresolved evidence explicit. Never promote a historical agent's description of an owner ruling without checking its provenance and applicability.

Capture every decision worth preserving in its appropriate repository document as part of the work. Do not leave accepted knowledge only in a conversation, issue comment or runtime log. Update the existing canonical document when it already owns the topic and scope; create a new one only when it has a distinct purpose. An issue can track the work and preserve discussion, but it is not a substitute for incorporating the resulting doctrine into the documentation.

Keep docs with the monorepo, workspace or module they describe. Link to common rules instead of copying them. Recommended new Markdown should state purpose/scope, use stable headings and suitable metadata, keep a rule with its conditions/exceptions, and link its sources and replacements. Accept compatible existing Markdown without forcing those authors to adopt our template. Do not generate empty documentation for every module or add non-Markdown readers to the current scope.

Use repository decisions, explicit relationships and review evidence for durable knowledge, not private agent memory. Checkpoints identify the exact commit, verified work and remaining work. Choose a context handoff when the task needs it; HiveX does not impose the retired machinery's fixed token thresholds. The CLI has no model execution profile. Preserve historical usage, including failures and unknown consumption, without reopening old operations.

The current knowledge workflow follows [ADR 0014](../adr/0014-reliable-markdown-and-explicit-relationships.md). Start with the authority map and current Markdown, then follow explicit dependencies, exceptions and replacements. The inferred graph runtime is retired; its historical behavior remains in the [archived CLI reference](../archive/runtime/graph-cli-0.7.8.md). Preserve work accounting and historical evidence rather than repeating graph checks for a green label.

Before acting, start with the authority map, deterministic search and exact reading, as the [`hivex` skill](../../skills/hivex/SKILL.md#recover-sources-before-deciding) requires; reuse only context read in the present context, never remembered or summarised context ([ADR 0012](../adr/0012-project-foundation-and-workflow.md#amendment-owner-2026-11-26-recover-before-acting)). Follow authored relationships as the task requires. HiveX supplies source evidence; the responsible agent verifies applicability against conditions, exceptions and implementation. Missing coverage or uncertainty limits the affected conclusion, and any finding refers to actual source/code versions.

## Retire mechanisms without losing knowledge

After knowledge recovery and replacement validation, remove obsolete orchestration code, scripts, hooks, configuration, tests, dependencies and active instructions. Do not carry an unused legacy framework into HiveX under another name. Preserve useful decisions in their canonical docs and retain necessary historical evidence in Git or a bounded private archive outside the active worktree. Do not rewrite Git history or destroy retained historical graph/SQLite evidence when retiring its engine.

A replacement workflow can be used before every historical artifact is retired when the remaining work is explicit. Complete closure requires useful historical knowledge in Markdown and obsolete active machinery retired wherever it is no longer needed. Validate the workflow against bounded real cases, not identity with an old model's graph or an exhaustive replay prerequisite. Release packages exclude private project evidence and retired runtime.

## Distribution

The installed command is `hivex` and the owner approved the MIT license. Since 0.12.0 ([#206](https://github.com/H1V35/hivex/issues/206)), HiveX is distributed as Git tags `vX.Y.Z` with prebuilt executables on GitHub Releases, which embed the six skills, the project foundation and the language templates; `cargo install` from a tag is the alternative. The npm package `@h1v35/hivex`, selected by the owner on 2026-09-08, is deprecated after 0.11.1 and receives no further versions. Adopting projects pin their release in `hivex.json`, as the [guide](../guide.md#pin-the-release) describes.

Releases ship `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc` executables. Quality tests the CLI contracts on macOS ARM64, Linux x86_64 and Windows x86_64; the Intel macOS executable is built on the ARM64 runner without running them. Add another target only with its own build and verification. Publication follows the [release procedure](../procedures/releasing.md).

Release archives contain only the executable, `LICENSE` and `THIRD-PARTY-NOTICES.txt`. The executable embeds the bundled skill files, so review changes to them for secrets, private project evidence and runtime stores before tagging. Publish only the archives the Release workflow built from the tag, never a local reconstruction.

## Shared project foundation

The [foundation decision](../adr/0012-project-foundation-and-workflow.md) adds a recommended documentation and workflow baseline to HiveX distribution. The CLI prepares missing files without model calls; the principal agent completes meaningful project content and migrates existing documentation when appropriate. Preserve monorepo, package and module authority and the adopting project's actual decisions.

HiveX adopts its own foundation as any project does (owner, 2026-12-10, [#287](https://github.com/H1V35/hivex/issues/287)). `hivex update` and `init`, run with the executable built from the repository, keep its committed skill copies, the pin in `hivex.json`, the skills section of `AGENTS.md` and the managed ignore rules current, and Quality fails while they would change the repository; the [development guide](../guide.md#development) gives the step. Where a foundation document is HiveX's own, the file at the foundation's path links the template HiveX ships instead of copying it, and the foundation's [engineering guideline](../../skills/hivex/assets/project/docs/guidelines/engineering.md) applies where this one is silent, as for names and checkable rules.

Keep AGENTS.md as a brief, consistent entrypoint with relevant pointers and indispensable project details. Use clear language, explaining a technical term when it matters to understanding or a decision, without explaining every term or changing the owner's requested level of detail.

## Knowledge before merge

Before writing, check the map and search current and relevant historical sources for an existing authority. Maintain that authority and its explicit relationships alongside the code change, keeping accepted, implemented and verified claims distinct before integration. Review affected rules with their conditions, exceptions, replacements, source versions and code. Validate links and source selection, preserve relevant history, repair easy actionable defects and resolve genuine contradictions. A change is not complete while a decision needed for its supported behavior remains unresolved.

Close review against a defined revision. Later source or code changes require review of their affected delta, rather than repeated certification of the entire repository. A graph warning is a claim to verify against current evidence; a real applicable defect still blocks, while historical graph state alone does not. Complete ingestion, zero unrelated graph warnings and graph export are not merge prerequisites under [ADR 0014](../adr/0014-reliable-markdown-and-explicit-relationships.md#knowledge-before-integration).

Preserve existing snapshots, local stores, candidates, adverse results, attempts, receipts and consumed budgets. Runtime retirement does not admit failed candidates or reset history. Current CLI commands invoke no model; apply the explicit 0.8 command migration and retain historical file bytes unchanged. Independent implementation review, applicable verification and owner merge authorization remain required.

## Relationships

- Implements [Knowledge before integration](../adr/0014-reliable-markdown-and-explicit-relationships.md#knowledge-before-integration): affected authorities, relationships and code are maintained and reviewed together before merge.
