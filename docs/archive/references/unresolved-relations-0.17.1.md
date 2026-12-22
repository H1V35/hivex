---
title: "Unresolved relations failing the whole query (0.17.1)"
status: historical
created_at: 2026-12-01
updated_at: 2026-12-22
archived_at: 2026-12-01
tags: [history, anchors, relationships]
source: https://github.com/H1V35/hivex/blob/7e96f2166b01e20f32893fda45e9a7b35ed1771e/skills/hivex/references/markdown.md
---

# Unresolved relations failing the whole query (0.17.1)

Up to 0.17.1, one ID repeated in a document made every anchored link to that document fail, and any declaration whose target or anchor did not resolve failed the whole `relations` or `search --locate` query, whichever document declared it. A marker that repeated the ID of its own heading also counted as a repeated ID. In an adopting project, one such marker stopped `relations` and `search --locate` for the whole project ([#279](https://github.com/H1V35/hivex/issues/279)).

On 2026-12-01 the owner approved, in [#279](https://github.com/H1V35/hivex/issues/279), three changes: a repeated ID affects only the links to it, and `check` reports it in its own document; a declaration of another source that does not resolve is a warning with partial coverage in `relations` and `search --locate`, and still a located finding in `check`; and a marker that repeats its own heading's ID names that section. The [Markdown reference](../../../skills/hivex/references/markdown.md#make-relationships-explicit) and the [guide](../../guide.md#navigate-authored-relationships) record the current rules. Malformed and duplicate declarations remain errors.

## Original text

The Markdown reference at the source revision, line 103, on resolving relationship targets:

> The CLI resolves the target range and current source version. It rejects missing or ambiguous anchors, out-of-project/excluded sources and malformed formal entries instead of guessing.

The same reference, line 105, on explicit IDs:

> For a stable ID independent of heading text, use `<a id="identifier"></a>`; IDs are exact and must not collide with another explicit or generated ID.

The [guide](https://github.com/H1V35/hivex/blob/7e96f2166b01e20f32893fda45e9a7b35ed1771e/docs/guide.md#navigate-authored-relationships) at the same revision, line 214:

> Invalid declarations, duplicate entries, missing targets and missing/ambiguous anchors are located errors.
