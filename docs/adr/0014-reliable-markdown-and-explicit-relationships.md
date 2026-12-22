---
title: Reliable Markdown and explicit relationships before inferred graphs
status: accepted
created_at: 2026-10-01
updated_at: 2026-12-22
tags: [adr, documentation, relationships]
---

# Reliable Markdown and explicit relationships before inferred graphs

## Reason

HiveX exists to give projects a reusable workflow and preserve decisions that code cannot explain. Knowledge retrieval should help implementing agents avoid contradictions while spending less context and fewer tokens. Repeated graph checks and repairs consumed more effort than the small source changes they maintained; some findings were false and some mappings were prepared incorrectly. Lower input size alone did not establish a reliable or economical workflow.

The owner approved prioritizing a reliable Markdown base, archived history and explicit relationships. The goal remains autonomous, source-grounded work; maintaining an inferred graph is not itself the outcome.

## Decision

Maintain one current authority for each meaningful topic. The documentation map directs a task to the relevant sources. Authors state dependencies, exceptions and replacements as ordinary Markdown links with their relationship and scope, rather than relying on inferred edges. Follow those links, including indirect dependencies, only as far as the task requires.

The [shared authored relationship contract v1](../../skills/hivex/references/markdown.md#make-relationships-explicit) fixes five literals, their direction and an exact `## Relationships` block. Deterministic CLI navigation resolves selected targets and cited ranges, reports incomplete coverage and rejects malformed or ambiguous declarations. Authors and reviewers remain responsible for semantic correctness; no model guesses the relationship type or reverses its meaning.

Before writing, the agent checks the map and searches existing current and relevant historical knowledge for that topic. Read likely matches and their replacements; update the existing authority for the same scope. Create another document only after establishing a distinct useful responsibility. This prevents parallel sources of truth from diverging.

Use the [shared decision/implementation state catalogue](../../skills/hivex/assets/project/docs/adr/README.md#decision-and-delivery-states). Approval, implementation, verification and permission are separate claims: an accepted future decision is not an implemented feature or an implementation GO. Missing state is unknown; current applicability still depends on scope, conditions and replacements.

The shared Markdown convention requires topic tags and exact lowercase documentary states in maintained metadata. Legacy sources remain readable; adoption normalizes their labels without losing scope, provenance or historical bodies. Tags use the existing lexical search rather than another index or inferred relationships. Corpus migration inventories and reads the intended sources; navigation and evidence links remain ordinary links when no formal relationship applies.

Separate replaced material into a declared Markdown archive while preserving original text, dates, provenance and reachable history. Keep applicable guarantees in their current authority; age alone does not retire them. A partially replaced decision keeps its live conditions and identifies the replaced scope.

Agents start with the map, deterministic source search and bounded reading. They expand to explicit dependencies, exceptions, replacements and relevant historical evidence. Apply settled decisions autonomously. Ask the owner only after reasonable available evidence and tools cannot resolve a consequential question, with sources, impact and a recommendation.

## Retire the inferred graph runtime

After validating explicit navigation, the owner approved the remaining five-point plan: complete source retrieval; remove graph/runtime code; close the shared methodology; measure bounded real use cases; prepare release and adoption. Search and runtime retirement are one coherent delivery because both replace the old extracted-decision query contract. Maintenance validation and adoption follow as useful independently verifiable changes.

Version 0.8.0 retires graph extraction, checks, inference, model-assisted consultation/review, repair, execution profiles, work orchestration and active snapshot operations. Source commands discover, search, navigate and read Markdown directly. They never open or change the historical graph stores. SQLite remains useful solely as in-memory FTS5/BM25 lexical search; do not add a persistent index or a second knowledge database without measured need. The [original runtime decision](../archive/adr/0010-practical-knowledge-assistance.md) and the [retired command record](../archive/runtime/graph-cli-0.7.8.md) keep their prior meaning; do not carry the old engine into the current package solely to interpret history.

Preserve the old package/Git checkpoint and required execution evidence before integration, including snapshots, failed/pending work, attempts, receipts, caches, budgets, uncertainty and consumption. Keep that evidence in a bounded private archive outside the active worktree; Git retains only the snapshots shared earlier. A retirement diagnostic replaces removed commands; no current path resumes or silently rewrites legacy data. The #152 candidate is superseded as an optimization of removed runtime, not admitted or called completed maintenance. Preserve its checkpoint and adverse results.

Evaluate retrieval against correct evidence recovered, agent context, query latency and maintenance cost together, not by identity with an old model graph or an exhaustive replay. The responsible agent follows available documents and tools autonomously before asking the owner. Do not introduce another inference accelerator without evidence that this simpler base falls short.

## Knowledge before integration

Maintain valuable Markdown and its explicit relationships before merging. Deterministic `check` validates affected outer documentary metadata, references and formal entries; authors/reviewers establish meaning and uniqueness of authority. The reviewer checks the affected authorities, current conditions, exceptions, history links and code together. Repair demonstrated contradictions, missing decisions needed by supported behavior, broken references and easy actionable defects. Do not leave durable decisions only in chats or tracker comments.

Recover settled rules before implementation and reconcile the affected authority during the same change. Keep delivery and evidence aligned with the actual code revision. This shared methodology applies to HiveX and its adopting-project foundation to prevent hallucinated rules and contradictions; installing an updated package does not silently replace an existing project's explicit owner policy.

Close the review against a defined source and implementation revision. Record new evidence as a bounded change to that review. A model finding is a claim to verify, not a reason to repeatedly certify the whole corpus. Current unresolved policy conflicts or implementation defects still block integration; a globally green graph, zero unrelated graph warnings or complete graph ingestion are not prerequisites, and historical graph state neither certifies the current Markdown base nor blocks unrelated work. This does not authorize ignoring a real problem surfaced by the graph.

Preserve existing graph snapshots, SQLite records, failed candidates, attempts, receipts, quality marks, native uncertainty and consumption. Do not reset accounting, relabel failures as success, rewrite historical output or erase evidence to complete this transition. Archive and report the #152 optimization as superseded with its unfinished results intact.

## Relationships

- Depends on [Versioned source authority](0001-versioned-project-knowledge.md): exact sources and their conditions govern current work.
- Depends on [Selective archival](0011-shared-knowledge-and-selective-history.md): replaced reasoning remains available without ordinary ingestion.
- Depends on [Project foundation](0012-project-foundation-and-workflow.md): reusable capabilities support the source-reading workflow.
- Implements [Versioned source authority](0001-versioned-project-knowledge.md): the reliable Markdown workflow applies source authority through focused reading and explicit references.
- Supersedes [Prior mandatory graph contract](../archive/adr/0010-practical-knowledge-assistance.md): replaces the mandatory inferred-graph requirement only; runtime/data safety stays applicable.
- Supersedes [Former graph merge gate](../archive/adr/0012-project-foundation-and-workflow.md#knowledge-before-merge-2026-09-18): whole-graph completeness and globally zero warnings are no longer integration prerequisites; applicable source/code defects still block.
- Supersedes [Retired graph runtime](../archive/runtime/graph-cli-0.7.8.md): removes model-assisted commands while preserving historical evidence and accounting.

## Preserved contracts and application

The [module boundaries](0013-domain-modules-and-execution-integrations.md), the [source-reading guide](../guide.md#recover-context) and [engineering policy](../guidelines/engineering.md#knowledge-before-merge) apply this decision. Choosing a future retrieval accelerator requires separate evidence.

## Delivery evidence

Source-only retrieval and runtime retirement are integrated under #157 / PR #158. Structural validation, shared capability guidance and bounded evidence-exposure cases follow under #159. The [dated measurements](../archive/validation/source-workflow-2026-10-01.md) report local costs and limitations. Release preparation remains separate from npm publication. The owner requested finishing HiveX and notification before any project adopts it; no project's migration is part of this delivery.
