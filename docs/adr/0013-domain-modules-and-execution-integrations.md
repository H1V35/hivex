---
title: Domain modules for deterministic Markdown retrieval
status: accepted
created_at: 2026-09-17
updated_at: 2026-12-22
tags: [adr, architecture, runtime]
---

# Domain modules for deterministic Markdown retrieval

HiveX remains a modular Rust monolith with small concrete interfaces. [ADR 0014](0014-reliable-markdown-and-explicit-relationships.md#retire-the-inferred-graph-runtime) governs the runtime these modules replaced; its [domain record](../archive/runtime/domain-contract-0.7.8.md) is archived.

## Module ownership

Documents own source selection, Markdown parsing, exact source coordinates, lexical search and authored relationships. SQLite search belongs beside that retrieval responsibility and runs in memory. Foundation owns safe preparation of missing project files and skill copies, project updates and the ponytail plugin installation in Claude Code and Codex (since 2026-10-19). Hook owns `hivex hook` (since 2026-11-26): answering Claude Code and Codex hook events with its session markers, keeping the user's record of the times it could not apply the rule ([#261](https://github.com/H1V35/hivex/issues/261)), and reading whether a project's host settings register it. CLI modules own arguments, bounded responses, continuation and process diagnostics. Shared error and compatibility utilities support those domains. Documents, foundation and hook do not depend on CLI or each other; the entry boundary composes them.

Keep submodules private and expose only operations/types consumers need. Reuse existing helpers and installed dependencies before adding an abstraction. There is no provider framework, model invocation, execution orchestrator or persisted query cache in the current runtime.

## Source identity

Source versions identify exact working-copy text; snapshot identities bind source selection and continuations. A changed source or option invalidates its continuation. Neither a version hash nor a valid relationship grants semantic approval or execution permission.

## Verification

Protect current observable boundaries: source scope and exact ranges, deterministic search/navigation, bounded responses, argument errors, safe initialization and preservation of retained file bytes. Retire tests and dependencies exclusive to removed behavior; test count is not an acceptance goal. The architecture gate follows only current domain declarations.

## Relationships

- Implements [Source-first product contract](0010-practical-knowledge-assistance.md#runtime-and-retrieval): runtime domains own deterministic source operations rather than derived interpretation.
- Depends on [Reliable Markdown](0014-reliable-markdown-and-explicit-relationships.md): authored knowledge and scoped review govern the replacement.
