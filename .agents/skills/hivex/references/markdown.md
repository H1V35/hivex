# Recommended Markdown foundation

Use this foundation when adopting HiveX. Prefer migration to its standard structure when reasonably possible, preserving and completing useful existing documents, their authority, history and links. HiveX accepts other Markdown layouts; the authority map and authored relationships guide source reading. The inferred graph runtime is retired.

The foundation combines a clear authority map, project purpose, domain language and maintainable decisions. The bundled documentation skill guides adoption and completion; no retired planning framework or external skill set is required.

When establishing engineering guidance, read the [language-template catalogue](../templates/README.md) installed with this skill and apply only the matching language-specific project template. Those standards belong in the adopting project's documentation, not in the common foundation or general skills. `hivex init` copies the catalogue with the skill, under `.agents/skills/hivex/templates/`.

## Give knowledge one authoritative home

Keep shared decisions at project or monorepo level. Package-specific or module-specific knowledge can stay with that package or module. Link shared rules instead of copying them into each area. Initialization prepares the core documents and directories. Complete project-specific drafts from evidence and the owner, and add further documents only for useful distinct purposes.

Before writing or creating a document, check the authority map and search existing current and relevant archived sources for the topic and its terminology. Read likely matches and their replacements. Extend the existing authority when it owns the same scope; create a document only after establishing a distinct useful responsibility, then update the map and callers. A failed keyword search alone does not establish that no authority exists.

A useful catalogue distinguishes:

- An authority map explaining where each kind of knowledge belongs.
- A PRD recording purpose, problem, vision, users and scope.
- A domain glossary defining the project's terms, with avoided synonyms where useful.
- Decisions and their reasons, often kept as ADRs.
- Guidelines containing design invariants and lessons worth applying again.
- Procedures for concrete operational or recovery tasks.
- Research and evidence identified as dated support, not automatically current decisions.

Prefer kebab-case for authored document and directory names, with numeric prefixes for ADRs where used. Keep conventional entrypoints such as `AGENTS.md`, `README.md`, `CONTEXT.md`, `PRD.md` and `SKILL.md`, and names required by the project's tools or language. Preserve necessary links and history when renaming or retiring files.

For example, a project may use `docs/README.md`, `docs/CONTEXT.md`, `docs/adr/`, `docs/guidelines/`, `docs/procedures/` and `docs/research/`. Keep standing rules and design guidance in `guidelines`, and instructions for carrying out tasks in `procedures`; avoid overlapping directories with indistinct purposes. These are the adoption defaults; an existing project may retain another arrangement where migration would not be appropriate. Multiple bounded contexts may have their own glossary and decisions with a small context map linking them; a monorepo need not duplicate one shared product glossary.

## Document dates

Markdown documentation inside a `docs/` directory, including nested project/module docs and documentation templates, has YAML frontmatter with nonempty `title`, `status`, `created_at` and `tags`. Root entrypoints such as `AGENTS.md`, `CLAUDE.md` and `README.md`, skills and other Markdown outside `docs/` do not require this documentary metadata. Keep metadata required by their own tools, such as skill `name` and `description`.

`title` identifies the document. `status` uses exactly one lowercase literal from the shared catalogue: `draft`, `proposed`, `accepted`, `rejected`, `superseded` or `historical`. Incomplete project templates remain `draft`, maintained approved guidance is `accepted`, and dated evidence or retired runtime material is `historical`. Keep scope, partial replacements and implementation evidence in the body rather than appending them to a status literal. Preserve an original accepted/rejected status in an archived decision when it records the decision at that time; archival scope and provenance distinguish it from present authority. Status never establishes implementation or permission.

`tags` is a nonempty YAML sequence of distinct topic keywords, using lowercase kebab-case. Reuse the project's domain terms and existing equivalent tags; avoid synonyms for the same topic, generic filler and copies of every word in the title. Tags aid lexical discovery, not authority, state or formal relationships. The CLI already searches their source text in frontmatter with ordinary `search`; it neither expands them into inferred edges nor provides a tag-only filter.

Use optional `implementation` for executable consequences, with exactly `not-started`, `in-progress`, `implemented` or `removed`. It describes the stated scope, not every capability mentioned in the document. Use `removed` only when the named implementation has actually been withdrawn, with the removal revision and preserved guarantees stated in the body. Archival location alone does not establish removal; a partial retirement must identify what remains active. Keep verification evidence, revision, partial scope and remaining work in the body. Acceptance, implementation, verification and permission remain separate; neither state field grants an execution GO.

Keep header fields in this order, omitting inapplicable optional fields: `title`, `status`, `implementation`, `created_at`, `updated_at`, `archived_at`, `tags`, `source`. Order does not change their meaning. Preserve required tool metadata outside `docs/` under that tool's convention.

`source` is optional text containing one stable reference to a document's origin, such as a commit-pinned URL. Use it for imported, adapted or archived material with an identifiable original; omit it for directly authored documents that need no origin reference. A committed original's URL includes its revision and path. An uncommitted capture points to the exact capture subsequently preserved in Git, not its base commit. Evidence citations remain in the body and justified connections in `Relationships`; `source` does not select authority or imply a relationship.

Existing Markdown remains readable. During adoption, explicitly map legacy states to the catalogue while preserving their qualifications and original evidence; do not introduce another maintained state such as `Living document`. Consolidate legacy `source_path`, `source_commit` and `source_revision` into `source`. Keep useful capture type, base context and original-byte hashes in a brief body provenance note rather than `source_kind`, `base_commit` or `source_sha256` metadata. A base revision identifies context, not uncommitted content. Preserve immutable historical bodies, including their original labels and tool-specific metadata, under their provenance boundary; new framing stays outside those bytes.

`created_at` is an ISO calendar date (`YYYY-MM-DD`) recording the document's creation. Preserve a documented creation date across moves; when it is missing, use the earliest verifiable creation in Git or explicit source provenance. That recovered date records the earliest known creation, not proof that the document never existed earlier. This shared convention replaces repetitive `created_at_source` metadata; record exceptional uncertainty in the body when needed. The former `date` key is renamed to `created_at`, and `updated` to `updated_at`.

`updated_at` is optional until a later content change. Maintain it when meaning, links or appended material change after creation; do not reset creation or add an update merely because a template is copied. Existing dates and Git-backed updates survive metadata-only migration.

An archived Markdown record also has `archived_at` for its first archival event. Retain its original `created_at`; later additions or repairs update `updated_at` and leave `archived_at` unchanged. Optional `source` identifies the original or preserved capture when needed. Fully archived ADRs live only in the archive: repair necessary callers rather than retaining duplicate current-path stubs.

Documentation templates carry their own source dates. `init` dates newly created project Markdown files under `docs/`, copies other bundled files unchanged with their UTC creation day and removes template update/archive dates, retaining their title and provisional status. It copies the plain `AGENTS.md` entrypoint, creates no `CLAUDE.md` and preserves all existing files byte-for-byte. Apply the same dating convention when an agent creates or maintains documentation. Implementation states and tags remain purpose-specific; dates do not grant authority, establish implementation or imply permission.

## Write decisions for the next reader

State what was decided and why. Include the scope, conditions and exceptions that change how the rule is applied. Link the source or decision it depends on or replaces. A short paragraph can be enough; optional sections should carry information rather than serve as boxes to fill in.

For a consequential architectural trade-off, an ADR might be:

```markdown
---
title: Remove private cached data when access is revoked
status: proposed
created_at: 2026-10-01
tags: [privacy, cache]
---

# Remove private cached data when access is revoked

Cached private data is removed immediately when access is revoked. The normal cache lifetime still applies while access remains valid. This prevents stale local access after a permission change. See the cache policy for the general retention rule.
```

Include the required title, truthful status, creation date and topic tags in documentation frontmatter. If a rule is replaced, identify the replacement and whether the change is partial. Keep the historical reasoning readable; do not silently rewrite the past. A missing status in legacy sources means uncertainty to resolve from the content, not permission to assume acceptance.

Keep decision status separate from implementation and verification. The [shared state catalogue](../assets/project/docs/adr/README.md#decision-and-delivery-states), also prepared by `init`, defines draft, proposed, accepted, rejected, superseded and historical decisions. An accepted choice may be unimplemented or only partly delivered. Record implementation scope and verification evidence independently when they apply; normalize legacy labels without discarding their conditions or inferring implementation. An accepted rule the code does not meet yet carries the catalogue's [pending-implementation mark](../assets/project/docs/adr/README.md#mark-a-rule-pending-implementation), which the change that implements it removes.

Use an ADR when the choice is consequential, reflects a real trade-off and would be surprising without its rationale. Do not create one for every routine edit or dependency. Sequential names such as `0001-short-decision.md` are convenient if the project adopts that convention.

## Make relationships explicit

The authored relationship contract v1 is a single root `## Relationships` block per document. That exact heading is reserved for formal document connections; rename a domain-language section with the same heading and preserve its prior anchor when needed. Its entries use one exact literal, one plain inline Markdown target and a nonempty plain-text explanation on one unindented hyphen bullet line (`- `). Blank lines are allowed; unknown labels, aliases, bold labels, free prose, multiple links, duplicate declarations or another Relationships block are diagnostics, not inferred relationships. Ordinary prose and links outside the block remain ordinary Markdown.

Formal relationships live in this block rather than a parallel `related` or `supersedes` frontmatter list. Avoid repeating the same relationship and scope with a reworded reason; structural validation cannot establish whether two differently worded declarations mean the same thing.

| Exact literal | Authored direction |
|---|---|
| `Depends on` | Dependent decision → prerequisite |
| `Exception to` | Scoped exception → base rule |
| `Supersedes` | Current replacement → prior decision; name any live part of a partial replacement |
| `Implements` | Procedure or rule → policy it carries out |
| `Extends` | Added scope → base decision; extension does not imply a prerequisite |

Use only relevant entries, not every type in each document:

```markdown
## Relationships

- Depends on [Retention policy](../guidelines/retention.md#work-records): unfinished attempts must survive cleanup.
- Exception to [Default cleanup](../procedures/cleanup.md#completed-work): referenced replacement work remains protected.
```

`Replaces`, `Extended by` and `Applied by` are not authored aliases. Express replacement with `Supersedes` and put `Extends`/`Implements` in the authority that owns the extension or procedure. Incoming navigation computes the inverse without storing a duplicate statement. Preserve the meaning and condition when normalizing existing prose; do not turn an extension into a dependency.

Targets are selected relative Markdown sources without a query component, optionally with an exact heading or explicit ID fragment (a question mark after `#` is fragment data); same-document `#anchor` links are valid. The CLI resolves the target range and current source version and never guesses. It rejects malformed formal entries, and leaves unresolved a target outside the selected sources (missing, excluded or out of the project) or a missing or ambiguous anchor. `relations` reports such a declaration of the queried document as a located error. A declaration of another source, and any in `search --locate`, is left out with a warning and partial coverage, so the query continues; `check` reports each as a located finding (owner, 2026-12-01, [#279](https://github.com/H1V35/hivex/issues/279)). A relationship source is the document; its declaration coordinates identify the entry. An anchor destination does not invent a section-specific source entity.

Heading IDs follow GitHub's rules. The slug lowercases each character of the rendered heading text, without image descriptions or line breaks; keeps only hyphens, spaces and the code points that are alphabetic, marks, decimal digits, connector punctuation such as `_` or join controls; and replaces each space with a hyphen. Other punctuation, symbols and whitespace are removed, so `A → B «C»` becomes `a--b-c`; accented letters remain. Most emoji are removed, but a letter-like one such as `🅰️` remains, as do the variation selectors and joiners inside an emoji sequence. Every heading with content, that is any rendered inline element such as text, an image, `<br>` or an empty link but not an HTML comment or closing tag, takes an ID in document order, quoted and list headings included even though they are not targets: its slug, or the slug with the next available `-1`, `-2` suffix when that ID is taken. Each heading, one without content too, then receives the next ID taken for its slug while one remains: `##`, `## 🎉` and `## 😀` receive an empty ID, `-1` and none. A heading whose ID is empty is not a target. Character properties come from Unicode 18 data and lowercase mappings from the standard library of the Rust release HiveX pins, so a code point assigned after GitHub's Unicode version may differ. A footnote reference inside a heading adds its number on GitHub but nothing here, and an opening HTML tag that GitHub's sanitizer removes, such as `<input>`, still counts as content here. For a stable ID independent of heading text, use `<a id="identifier"></a>`; IDs are exact and must not collide with another explicit or generated ID. A marker whose ID is the one generated by the heading whose section it takes, the heading containing it, the nearest following one or, when none follows, the preceding one, names that same section from its marker and does not collide; any other repeated ID is ambiguous. An ambiguous ID leaves unresolved only the links to it, so links to the document's other sections still resolve, and `check` reports the repetition in that document on its later line (owner, 2026-12-01, [#279](https://github.com/H1V35/hivex/issues/279)). Fenced code and quoted headings/anchors are not targets. A heading range ends before the next heading of the same or higher level; an explicit ID inside a heading's text takes that heading's section; any other explicit ID, including one on the line right after a heading, starts at its marker and includes the nearest following heading's section (or the preceding section if no heading follows). This supported anchor convention is deterministic; do not assume every other Markdown renderer uses the same slug algorithm.

HTML comments and raw-text elements such as `script`, `style` and `textarea` do not create anchors. Navigation validates at most 2048 declarations across its scanned sources; excess returns `RELATION_LIMIT`, without truncating validation or reporting a complete result. Documents support at most 32768 heading/explicit anchor records; excess returns `ANCHOR_LIMIT`. A query retains at most 65536 target anchor records in memory; excess is explicit and can be avoided by narrowing source selection.

`relations <document>` returns direct authored connections and incoming connections from ordinary sources, with the declared `from`/`to` unchanged. It reads historical declarations only when that source is queried explicitly; historical destinations remain reachable. Pagination binds its cursor to the source snapshot and query options, counts the complete serialized UTF-8 response and never cuts a relation. Explicit coverage limits remain visible. Navigation does not infer relationships, recurse automatically or certify semantic truth.

Authors and reviewers judge meaning, reason and conditions. A deterministic reader/checker verifies syntax, direction encoding, selected targets and anchors. Follow relevant links, including indirect dependencies, by querying the next document and reading the cited destination range. Reuse visited versions/ranges instead of repeatedly traversing cycles. A known authority can be read directly; queries are capabilities, not mandatory phases. Update relationship entries and callers when a target or scope changes.

When migrating documentation, inventory the project-owned sources, including unselected notes and relevant history. Read each maintained document and the governing context of its destinations to find justified connections, including those expressed without a link. Classify legacy `Related` lists and wikilinks by meaning; normalize useful maintained navigation to relative Markdown links. Indices, citations and provenance stay ordinary links when none of the five relationship types applies. Do not manufacture dependencies, inverse duplicates or empty blocks to satisfy a count. Preserve immutable archive bodies; declare later replacements in their current authority and keep historical notation accessible through provenance. Record the reviewed scope and unresolved gaps in the existing task/review; structural success cannot establish that no declaration is missing.

## Recover enough context to apply a rule

A search passage locates possible evidence; even a complete section does not establish all applicable rules. Use `context.complete` and its coordinates to expand incomplete results; reuse complete returned context. Before applying it, recover the complete relevant section and the document context that governs it, including scope, definitions and qualifications outside the match. Read the whole authority when those boundaries are unclear. A section or anchor range can also omit a document-wide condition. Reuse context this agent inspected in its present context while its source version is still current; another command is unnecessary only for that context. Remembered or summarised context is not inspected context. A locating search result, with its headings, excerpt and relationship kinds, is also enough to orient, not to apply. A read-only helper's verbatim quote is enough to orient, not to apply: read each rule you apply with `read` on its exact range, as the [`hivex` skill](../SKILL.md#recover-sources-before-deciding) says.

Follow relevant authored links in both directions, including indirect prerequisites, exceptions and replacements, and read their applicable text. Inspect warnings, coverage and continuation; finish needed ranges and pages before treating them as inspected. Missing search matches, absent declarations and structural success do not prove there are no other applicable rules. Use the authority map, ordinary links, domain terms and available sources to resolve gaps; consult history when it explains a relevant replacement or qualification.

Before acting, establish which rule applies, its scope and conditions, relevant exceptions or replacements, and how the proposed behavior respects them. Ground that interpretation in identifiable source versions and passages, distinguishing explicit rules from assumptions or unanswered questions. State it as a brief list of the applicable rules, each in words with its document, line and the owner's date, in the task's existing plan, brief or review, and in the pull request only those specific to its change; do not create a separate certificate or repeat every source. The independent reviewer checks this interpretation against the actual sources and implementation, not only a paraphrase.

Expand until the consequential questions for the task are resolved by evidence, not until every repository document has been read. Apply settled decisions autonomously. If reasonable documentation and tool use cannot resolve a consequential gap, ask the owner with the sources, impact and a recommendation. No CLI result or self-reported comprehension can certify semantic completeness.

## Compact an ADR without losing its history

When replaced text obscures a decision's current meaning, preserve that history in a clearly marked Markdown archive and keep the active document focused on applicable rules, reasons, dependencies and exceptions. Remove a fully archived ADR from the current directory and update necessary callers to its archive or current replacement. Preserve referenced anchors or update their links. Do not archive a live exception merely because it is old, or change what an earlier decision meant while shortening its current presentation.

A project may use `docs/archive/adr/` for this purpose; other layouts remain valid. Historical evidence should be available for focused consultation without being loaded into every model context. Declare its relative globs in `hivex.json` under `archive`, then use the installed CLI's `--source` selection or a known relationship for bounded retrieval. Compaction must not silently make necessary evidence inaccessible. The principal agent maintains and migrates the documents. The CLI prepares missing foundation files; source moves require maintained caller links and fresh query snapshots, without deciding product doctrine or silently renaming sources.

## Keep the glossary focused

Define each project-specific concept briefly and use that term consistently. A glossary explains what a concept is; it is not an implementation manual, task plan or collection of general programming terms. Group related concepts when it helps and link context-specific definitions instead of copying.

Code and executable contracts explain mechanics. Markdown preserves the intent, constraints, decisions and reasons that code cannot explain. Update that knowledge alongside the change rather than leaving the only explanation in a conversation or private agent memory.

Before changing behavior, recover the existing authority and follow its relevant dependencies, exceptions and replacements. During the same change, reconcile the resulting code, documentary rules, implementation state and evidence. Before integration, independently review that affected set against a defined revision and repair contradictions or unsupported claims. This maintenance prevents the next agent from implementing against obsolete intent; link and format checks alone cannot detect a hallucinated rule. New evidence reopens only the affected review scope.

## Keep the agent entrypoint small

Use a short `AGENTS.md` with orientation and knowledge pointers, development/verification guidance and project-specific constraints only where needed. Link the relevant authority with enough context to know when it matters. Do not duplicate the PRD, glossary or guidelines, or require every document on every task.

The public [AGENTS.md convention](https://agents.md/) uses ordinary Markdown. Keep agent entrypoints plain and concise; HiveX's documentary metadata applies inside `docs/`, not to these entrypoints.

This convention carries out HiveX's [selective history decision](https://github.com/H1V35/hivex/blob/main/docs/adr/0011-shared-knowledge-and-selective-history.md): authors preserve dates and provenance while keeping live authorities concise. The link is absolute because this skill is copied into other projects.

## Validate affected knowledge

Run `check --source <document>` for the affected authorities and callers, or `check` for selected sources. It validates the outer metadata convention under any `docs/` directory, including nested docs, documentation templates and archived wrappers, alongside formal relationship grammar, the form of pending-implementation marks and selected local Markdown targets/anchors without a model. Metadata checks cover required/allowed fields, order, YAML types, closed states, real calendar dates and distinct lowercase kebab-case tags; the outer YAML limit is 65536 bytes. Native headers outside `docs/` keep their own convention. A Relationships block is not required. Archived body declarations are checked only through explicit source selection or `--historical`; a historical destination remains readable without validating all of its old prose or inner original headers. Unknown or excluded references are located findings, not silently skipped evidence.

Review every finding against its source/scope. An incomplete source load is `partial`; invalid references or declarations produce `failed`, with paginated findings and source-bound continuation. A `ready` report confirms only the stated structural metadata/reference scope. Report counters distinguish the document union, metadata checks and body-reference checks. The checker neither fetches `source` references nor verifies provenance or dates against Git. Authors maintain meaning under the convention above, and legacy source layouts remain readable during migration. It cannot find an undeclared relationship, establish a unique semantic authority, verify implementation/permission or resolve contradictory rules. Authors and independent reviewers perform those checks against the actual task and source/code versions.
