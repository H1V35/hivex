---
name: hivex-git
description: Manage issue triage, execution tickets, branches, commits, pull requests, CI, merge conflicts and completed-work cleanup under project conventions and existing authorization.
---

# Keep work and Git coherent

Read the project's tracker/Git conventions, relevant issue and working state. Preserve unrelated work. Reuse an issue when its scope fits; read-only retrieval needs no new ticket. Define the outcome, boundaries and useful acceptance evidence, splitting only for independent results or actual dependencies.

## Triage

Follow the project's guide or the [foundation triage guide](../hivex/assets/project/docs/guidelines/triage-labels.md). Recover relevant prior decisions, including why work was rejected, before reopening the question. The decisions an issue's body records bind its work; when a newer owner requirement conflicts with one, surface the difference and update the issue. Write an owner's decision the day it is taken, with its durable reasons, in its existing Markdown authority instead of another knowledge database, as `hivex-document` says, and link that passage from the issue instead of summarising it there. The issue keeps what belongs to the tracker: the evidence of verification and the list of what remains. A later decision names the one it replaces.

Use the [common label catalogue](assets/labels.json) when adopting or aligning labels. Preserve useful project areas and transfer issue classification before retiring aliases. `epic`, `research`, `prototype` and `decision` describe work independently of a skill; a generic task label can be retired once its useful meaning is retained. Readiness, participation, dependencies and risk are distinct; labels grant no permissions and select no model.

Use native blocking/sub-issue relationships when helpful. A label alone does not establish readiness, and defined work needs no decision-map hierarchy.

## Publish and integrate

Start a coherent branch from the integration branch freshly fetched from the remote, never from a local copy or another pull request's branch; move work begun on a wrong base to a new worktree by cherry-picking its commits. Follow the project's commit format and language, with Conventional Commits as a useful default. Hooks always run, never skipped with `--no-verify`. Do not rebase, `reset --hard` or stash the whole tree with a bare `git stash`. Add files by name, and never commit debugging probes or local test files. Check the diff and applicable verification; link the PR to its issue and explain the resulting behavior, validation and material limits. The PR lists the decisions it applies, each in words with its document, line and the owner's date, under a heading in the tracker's language. That list covers every area the diff touches; a PR whose list leaves an area uncovered is not ready. Use structured arguments or a body file for multiline text and follow the project's draft convention.

Follow CI to an actual result and confirm the independent review covers the revision being integrated under the project's engineering policy, checked the decision list's coverage and names in its verification the HiveX commands the reviewer ran in the session that reviewed that revision. Reuse valid verification. Resolve conflicts from both changes' intent and check affected behavior. Preserve shared history; avoid direct integration-branch pushes and force pushes.

Verify the project's knowledge-before-merge requirements, using the [foundation policy](../hivex/assets/project/docs/guidelines/engineering.md#knowledge-before-merge) when establishing them. Review the current Markdown, explicit relationships and affected code together. A real source or implementation defect still blocks; historical graph coverage alone does not. Neither green CI nor a model label replaces that evidence.

Merge when the branch contains the current integration branch, CI passed on that combined state, required review passes, the integrator has read the diff and existing owner authorization covers it. A change that grants, consumes or narrows a permission, an edit to the project's record of authorizations that does so included, is shown to the owner explained in words and merges only with the owner's explicit approval of that head, even where the project delegates merges. Update the appropriate checkout safely after integration.

## Clean up completed work

Remove local/remote branches and worktrees belonging to completed work. Establish integration for implementation branches. Research, evidence and prototypes may have another end state: preserve useful results and required history before retiring them.

Keep unfinished, uncertain or unrelated work. Age, no PR or no open issue does not prove completion. Do not discard unmerged work to bypass a deletion refusal; establish integration, preservation of needed results/history, or explicit authorization to discard it. Preserve required evidence before cleaning execution state.

Work also leaves residue outside its worktree, such as caches, simulators or devices, containers, evidence and temporary folders. Record each while working and remove it when the work closes, after preserving what must be kept. Move files and folders to the Trash, never deleting them permanently; remove what a tool manages, such as simulators, containers or images, with that tool's own command, and only what this work declared or created. Never remove another session's or unfinished work.
