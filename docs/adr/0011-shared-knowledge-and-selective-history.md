---
title: Selective documentary history
status: accepted
created_at: 2026-09-11
updated_at: 2026-12-22
tags: [adr, documentation, history]
---

# Selective documentary history

The owner accepted two changes while reviewing the project under [HiveX #17](https://github.com/H1V35/hivex/issues/17). Long ADRs mix current rules with replaced text, increasing ingestion cost and ambiguity. Keeping the then derived graph only in a local store also left no shared history. Markdown remains authoritative. The [original decision](../archive/runtime/history-contract-0.7.8.md) and [0.7.8 guide](../archive/runtime/guide-0.7.8.md) keep how that graph was shared.

## Compact current decisions, preserve accessible history

An author may move replaced decision text into a clearly historical Markdown archive, preserving the original text, dates and provenance. The current ADR retains the applicable decision, reasons, dependencies and exceptions, with links to its history and replacements. A fully archived ADR is removed from the current directory. Update necessary callers to its archive or live replacement instead of keeping a duplicate pointer. Preserve referenced anchors or update their callers; age alone never makes a still-applicable condition obsolete.

`docs/archive/adr/` is one valid convention, not a required layout for every project. Historical sources remain explicitly available for bounded retrieval when needed. They do not enter ordinary search simply because they are accessible. HiveX must respect the project's declared source scope and report unavailable necessary evidence rather than silently omitting a dependency or treating an old rule as current. The author performs documentary compaction; HiveX does not rewrite project decisions automatically.

## Share sources

Commit maintained Markdown, explicit relationships and source history together. A fresh clone can retrieve them directly. `archive` globs mark historical sources for explicit reading/search; the `history` field remains a compatible configuration alias and both cannot be specified together. Exclusions still govern source selection.

When moving or consolidating Markdown, preserve useful dates and provenance, maintain caller links and anchors, and review affected current meaning. The author performs semantic migration; HiveX does not rewrite decisions automatically. A source move changes query snapshots/cursors and must not make an old excerpt appear current.

## Relationships

- Depends on [Versioned source authority](0001-versioned-project-knowledge.md): historical evidence is distinguished from current decisions.

## Application and qualification

The [Markdown convention](../../skills/hivex/references/markdown.md#compact-an-adr-without-losing-its-history) and [history catalogue](../archive/README.md) apply the archival contract. [ADR 0014](0014-reliable-markdown-and-explicit-relationships.md#retire-the-inferred-graph-runtime) governs the evidence of the retired runtime.
