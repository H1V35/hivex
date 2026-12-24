---
title: Practical project knowledge through deterministic sources
status: accepted
created_at: 2026-09-09
updated_at: 2026-12-24
tags: [adr, retrieval, runtime]
---

# Practical project knowledge through deterministic sources

This decision owns HiveX's retrieval/runtime and distribution choices. The [product brief](../PRD.md) owns purpose, users, intended outcomes and scope. [ADR 0014](0014-reliable-markdown-and-explicit-relationships.md) records why reliable Markdown and authored navigation are the base, and what they replaced; the [original decision](../archive/adr/0010-practical-knowledge-assistance.md) keeps this document's history.

<a id="runtime-and-compatibility"></a>
## Runtime and retrieval

The Rust CLI uses deterministic source discovery, lexical passage search, authored relationship navigation and exact reading. SQLite FTS5/BM25 runs in memory per search and remains useful without a persistent knowledge database. No command invokes a model or requires a provider profile. Keep results bounded and report omitted sources, unread continuation and historical scope honestly. Lexical relevance and valid links do not establish semantic applicability.

Keep lexical ranking units separate from context recovery. Whole-section indexing changed the ordering adversely in a bounded repository sample; retaining the original windows preserves discovery while structural expansion recovers qualifications beyond a window boundary. An expanded range contains its original match and can cover adjacent sections. Limit automatic expansion, expose larger ranges for focused reading and reuse overlapping evidence. Structural completeness of that range does not establish semantic completeness of a task.

## Distribution and verification

The command is `hivex`, license MIT. Releases are Git tags with prebuilt executables on GitHub Releases for macOS (ARM64 and x86_64), Linux x86_64 and Windows x86_64, or `cargo install` from a tag. The executable embeds the six workflow/knowledge skills, the project foundation and the optional language templates, and needs no JavaScript runtime or model integration. Additional targets require their own behavior and artifact verification. The [guide](../guide.md#install-the-cli) and [release procedure](../procedures/releasing.md) own installation and publication; installing HiveX does not replace an adopting project's owner policy.

This replaces, since 0.12.0 ([#206](https://github.com/H1V35/hivex/issues/206), 2026-10-19), distribution through the npm package `@h1v35/hivex`, deprecated after 0.11.1, whose reasoning the [original decision](../archive/adr/0010-practical-knowledge-assistance.md) keeps.

Validate observable retrieval, failures, source changes, history and preservation at useful boundaries. Measure relevant evidence recovered, context read, latency and maintenance effort together. Include indirect dependency, exception, conflict, insufficient evidence and source-change cases.

## Relationships

- Implements [Product requirements](../PRD.md#scope-and-non-goals): the source-only runtime and distribution choices carry out the accepted product scope.
- Depends on [Versioned authority](0001-versioned-project-knowledge.md): exact source evidence governs decisions and their applicability.
- Depends on [Selective history](0011-shared-knowledge-and-selective-history.md): historical reasoning remains available with current scope identified.
- Depends on [Markdown navigation](0014-reliable-markdown-and-explicit-relationships.md): deterministic retrieval and explicit links are the base this runtime serves.
