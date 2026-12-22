---
title: Project foundation and adaptive workflow
status: accepted
created_at: 2026-09-13
updated_at: 2026-12-22
archived_at: 2026-10-01
tags: [adr, workflow, adoption]
source: https://github.com/H1V35/hivex/blob/1e3768f65f901522a63e00bde51069020049e123/docs/adr/0012-project-foundation-and-workflow.md
---

# Project foundation and adaptive workflow

Adopting HiveX should establish a useful base for autonomous project work as well as reusable knowledge. Distribute a small documentation foundation and five independent skills for design, documentation, implementation, review and Git/triage, alongside the knowledge-support skill. This extends the distribution scope of [ADR 0010](0010-practical-knowledge-assistance.md); the CLI does not become a development-session orchestrator or the principal reviewer.

`init` prepares missing project Markdown, source configuration and Git visibility rules with no model calls. It preserves existing files and local knowledge. The principal agent completes purpose, vision and domain language from actual evidence and owner decisions, and guides migration to the standard where reasonably possible. Preserve useful content, links, history and monorepo/package/module authority. Existing layouts remain valid inputs to knowledge operations.

The owner retained project-local package installation when simplifying onboarding. `init` also prepares a `CLAUDE.md` import of `AGENTS.md` and relative links for the six packaged skills in `.agents/skills` and `.claude/skills`. Existing skill entries remain owned by the project and are preserved, including custom or stale links; the agent inspects those before replacing them. Parent symlinks and incompatible path types fail validation before any writes. The complete package supplies the skill assets; moving its executable alone does not install them. The presentation README stays short and the packaged [CLI guide](../../guide.md) owns detailed usage.

Use mature, reusable engineering and documentation practices, leaving a consumer's product, stack, host and historical authorization details in that consumer. Prefer DDD and meaningful module responsibilities without imposing hexagonal architecture or speculative abstractions. Work uses the capabilities it needs; neither every planning stage nor additional tickets are compulsory when the change is already defined.

Choose tests by value and risk, including critical flows, stable rules and regressions. TDD is optional and reserved for critical flows whose behavior is sufficiently defined. Use one independent review by default, and another when concrete risk or findings warrant it; the reviewer uses the implementation agent's model and effort. The knowledge model remains a separate role. Start knowledge assistance with local retrieval and source reading, calling the model when it adds value. Preserve budget, history and uncertainty rather than rerunning work to obtain approval.

Use readiness, participation, dependency, type, scope and risk labels for their distinct purposes. Labels neither select models nor grant permission. Work labels such as `epic`, `research`, `prototype` and `decision` should survive replacement of a skill; avoid aliases that repeat existing meaning.

Keep AGENTS.md as a concise entrypoint, with orientation, development/verification guidance and relevant project-specific constraints. Its links identify when an authority matters; they do not force every source into every task. The [open AGENTS.md convention](https://agents.md/) requires no fields beyond ordinary Markdown, so the foundation supplies a recommended shape rather than a proprietary schema or line-count limit.

Skills use focused descriptions and conditional references, preserving the user's scope and existing authorization. Retire superseded general skills only after their useful capabilities and callers are covered; specialized skills remain separate. Communicate in clear language, briefly explaining unfamiliar technical terms when they matter to understanding or deciding.

## Amendment: compact skills and critical-flow TDD

The owner clarified this foundation on 2026-09-13: replace the former external general skill set completely after covering active callers, including its generic personal, writing and provider-specific utilities. Preserve only non-obvious guidance that improves the adopted workflow; keep unrelated technical specialties separate. Handoff needs no dedicated skill or reference.

Apply the same economy to entrypoints and supporting references. Do not recreate the old catalogue as a reference library, prescribe an arbitrary line cap, or include tutorials for capabilities the model already provides. Existing guidance can be sufficient without porting another resource. TDD remains optional even for critical flows and is reserved for sufficiently defined critical behavior. Other checks and tests require concrete value, not compliance with a testing ritual.

## Amendment: skill and execution responsibilities

On 2026-09-16, the owner approved separating reusable task guidance from execution mechanics. Skills provide domain knowledge and criteria for their capability. The host agent harness coordinates agents, applies their model/effort configuration and manages execution permissions, processes and session limits. Skills do not implement another orchestration or permission layer.

Project Markdown retains workflow policy, including independent review and matching the responsible implementer's model and effort. The harness must support that policy; removing duplicated skill instructions does not configure it automatically. HiveX's own versioned evidence, persisted work budgets, recovery and uncertainty remain CLI contracts. Its skill retains the conditions needed to use those capabilities correctly and routes advanced mechanics to the existing CLI manual.

## Knowledge before merge (2026-09-18)

The owner extended the foundation with a mandatory knowledge-before-merge policy for adopting projects. Maintain valuable Markdown and its derived graph before integration, resolve active warnings with evidence and leave no pending current-source ingestion/checks or stale/unavailable current dependencies. Keep changes in the owning authority and export the graph with its Markdown; later source edits require renewed freshness checks.

A native `partial` result does not alone establish a current defect: historical references and native quality marks may remain after review. Record the independent reviewer's disposition against current sources without deleting history, promoting native quality or repeating checks for a green label. Actual contradictions, missing decisions needed by supported behavior and uncertain execution still block. An explicitly deferred capability may be disposed of while its authority prohibits implementation or activation until its prerequisites are met; roadmap inclusion alone does not make it currently supported behavior. Being unrelated to one PR is insufficient.

The canonical reusable policy is in the [engineering foundation](../../../skills/hivex/assets/project/docs/guidelines/engineering.md#knowledge-before-merge), linked from its tracker procedure. Adoption and Git skills route to that authority instead of implementing a harness or CI orchestrator. `init` supplies it to new projects and preserves existing files; the adopting agent must incorporate it into an existing project's appropriate authority, preserving explicit owner decisions. Installing an updated package does not retroactively rewrite project policy. This gate supplements implementation review, behavioral verification and the project's merge-authorization policy.

## Review amendments replaced on 2026-12-22

The [decision of 2026-12-22](../../adr/0012-project-foundation-and-workflow.md#engineering-and-independent-review) replaces these passages of the current decision, quoted from [`7cc81d1`](https://github.com/H1V35/hivex/blob/7cc81d17d6447cbaa6cdb350001d08fc89276728/docs/adr/0012-project-foundation-and-workflow.md) with their links pinned to that revision and one private project's name replaced with «an adopting project».

Amendment (2026-10-03): cross-vendor review (line 43):

> The owner replaced the same-model reviewer rule. A reviewer from a different model vendor surfaces defects a same-vendor review misses; in an adopting project it caught defects the same-model review had approved. Implementation currently runs on Claude Code, so the foundation's initial reviewer is `gpt-6.1-sol` with `xhigh` effort, read-only through Codex, following `hivex-review`. Projects record their reviewer profile in their engineering guideline and may change it while keeping a different vendor. The foundation ships the [independent review procedure](https://github.com/H1V35/hivex/blob/7cc81d17d6447cbaa6cdb350001d08fc89276728/skills/hivex/assets/project/docs/procedures/independent-review.md) with its report schema.

Amendment (2026-10-19): reviewer when no other vendor is available (line 59):

> The cross-vendor reviewer remains the default and the reason above still holds. When no model from a different vendor is available, the review uses the implementer's vendor in a new session that never saw the implementation, and the review record states that independence level; it never falls back silently. The [independent review procedure](https://github.com/H1V35/hivex/blob/7cc81d17d6447cbaa6cdb350001d08fc89276728/skills/hivex/assets/project/docs/procedures/independent-review.md) operates both cases, and the project's engineering guide records the profiles.

Amendment (owner, 2026-11-26): the owner's decision on the failure warning and the coverage check (line 83):

> The owner decided: «Después, en HiveX: cuando el hook deje pasar por un fallo, que el aviso llegue también al agente (additionalContext) y quede registrado, para que un fallo silencioso se detecte. Y en cada PR, comprobad que «Decisiones que aplica» cubre el tema del cambio, porque una búsqueda cualquiera desbloquea el hook.» ([#261](https://github.com/H1V35/hivex/issues/261)).

Amendment (owner, 2026-11-26): review checks coverage (line 87):

> The hook cannot tell whether a recovery covered the change's topic, so review checks that. The reviewer checks that the pull request's list of decisions covers every area the diff touches and reports an uncovered area as a finding, and the review's verification names the HiveX commands it ran in the session that reviewed the final revision; a report without them is incomplete. A pull request is not ready while its list leaves an area uncovered. `hivex-review`, `hivex-git` and the independent review procedure template apply this, and the [guide](https://github.com/H1V35/hivex/blob/7cc81d17d6447cbaa6cdb350001d08fc89276728/docs/guide.md#when-the-hook-cannot-apply-the-rule) describes the hook's part.

Amendment (owner, 2026-11-26): the coverage check's two missed cases (line 93):

> The independent review procedure template also covers the two cases a review's coverage check missed: a review that ran before its pull request was opened, and a list of decisions that changed without a new commit. The reviewer's session is resumed with the current list and checks it against the full diff it reviewed, and the earlier reports are kept.

Amendment (owner, 2026-12-09): the review procedure (line 112):

> - The independent review procedure template checks every finding against sources and code and rejects a false one with that evidence; of the rest, it rejects a `low` or `info` one only when its only effect is a defence for a hypothetical case. A change of the reviewer's model calls for a full review in a new session instead of any resumed one, including the coverage check of the [proportionate-record amendment](https://github.com/H1V35/hivex/blob/7cc81d17d6447cbaa6cdb350001d08fc89276728/docs/adr/0012-project-foundation-and-workflow.md#amendment-owner-2026-11-26-a-proportionate-failure-record), and each full review keeps its evidence in its own directory.

Amendment (owner, 2026-12-15): the review procedure (line 155):

> - The independent review procedure template applies that criterion in «Verify and record». It replaces the rule of the [amendment of 2026-12-09](https://github.com/H1V35/hivex/blob/7cc81d17d6447cbaa6cdb350001d08fc89276728/docs/adr/0012-project-foundation-and-workflow.md#amendment-owner-2026-12-09-rules-validated-in-an-adopting-project) that rejected only a `low` or `info` finding for a hypothetical case and applied every other one. A new section reviews a written design as a delta does, by its SHA-256 and the code revision it changes, and again once it changes to settle findings. `hivex-review` asks a defect's finding for the steps that reach it today.
