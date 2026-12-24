---
title: "Issues, triage and pull requests"
status: accepted
created_at: 2026-09-13
updated_at: 2026-12-24
tags: [workflow, issues, review]
---

# Issues, triage and pull requests

HiveX uses GitHub issues and pull requests in `H1V35/hivex`, with the `gh` CLI. Work is issue-first. Small changes that coincide share a branch and PR, and only a large or risky one gets its own, as the [engineering guideline](../guidelines/engineering.md#development-and-verification) says; the PR links the issue of each change it carries. Tracker/PR text and commit messages are Spanish; code, branches and repository Markdown are English. Because the repository is public, its files, branches, commits, issues, PRs and comments name or link no private project; describe one that uses HiveX as an adopting project (owner, 2026-12-22, [#316](https://github.com/H1V35/hivex/issues/316#issuecomment-7950739001)). Commits, issues and PRs from before that date stay as they are. Commits and PR titles use an emoji followed by a Conventional Commit type/scope and a Spanish description.

## Define and select work

Read the relevant issue, discussion and dependencies. Reuse an existing issue when its scope covers the request or finding; create a separate one when it is independently actionable or cannot fit the current scope. HiveX applies the foundation's [rules for residue and routines](../../skills/hivex/assets/project/docs/procedures/issue-tracker.md#define-and-select-work): residue that work finds outside its issue's scope is noted on that issue, and a routine that finds work proposes its issues to the owner. Read-only retrieval does not require a new issue.

Describe the intended outcome, boundaries and useful acceptance evidence. Split work into independently verifiable changes when that helps execution. Do not require a separate spec, a long user-story list or decision-map hierarchy for a task already defined.

Apply the [triage labels](../guidelines/triage-labels.md) consistently. Work is selectable when its scope is ready and actual blockers are resolved. Labels do not authorize external actions or select the model. Ask only for decisions or information that cannot be recovered from existing evidence.

## Implement, review and integrate

Start from the current integration branch. Use the project's commit conventions; Conventional Commits provide a useful default. Prefer existing checks and native Git/tracker capabilities to an additional orchestration layer.

Complete the relevant verification, then open a clear PR linked to its issue. Explain the resulting behavior, the validation actually completed and material limits. Neither PRs nor commits carry a link to the Claude session or thread that prepared them, because the repository is public and nobody else can use it; those from before that date keep theirs (owner, 2026-12-24, #288: [PRs](https://github.com/H1V35/hivex/issues/288#issuecomment-8027812391) and [commits](https://github.com/H1V35/hivex/issues/288#issuecomment-8028049706)). Have it [independently reviewed](independent-review.md) before integration. Follow CI to an actual result; a queued or skipped check is not a pass.

The owner reserves the final merge decision for each PR. Agents prepare reviewed, passing PRs and stop before integration unless the owner explicitly approves that specific PR. Do not infer authority from a general implementation GO, readiness labels or access to the owner's GitHub credentials.

`main` requires a pull request, an up-to-date successful `quality` check from GitHub Actions and resolved review conversations. Force pushes and deletion are blocked. Only the owner's account currently has repository write access. Public visibility permits reading and proposing changes, but does not grant merge access. The owner removed the separate update restriction on 2026-09-17; normal merges remain subject to the integrity requirements. Granting write access to another collaborator would also grant merge access under those requirements. Do not require a second person's approval on owner-authored PRs: GitHub does not allow self-approval. Review evidence and the owner's final merge decision remain separate. These account-level controls cannot distinguish the owner from tools using the owner's credentials, so agents must also honor the per-PR authorization policy.

Preserve shared history and clean up the local/remote branches and worktrees belonging to finished work. Implementation changes must be integrated; completed research, evidence or prototypes must have their useful results and required history retained before cleanup. Keep unfinished or uncertain work intact, regardless of branch age or whether it has a PR. Do not discard unmerged work without an established disposition and the applicable owner authorization.

Record durable decisions in the appropriate Markdown authority and maintain their explicit relationships under the [knowledge-before-merge policy](../guidelines/engineering.md#knowledge-before-merge). A tracker discussion is useful evidence but does not replace maintained project documentation.
