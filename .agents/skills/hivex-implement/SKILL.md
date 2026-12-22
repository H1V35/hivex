---
name: hivex-implement
description: Implement a defined change, diagnose a bug or refactor code with useful verification and independent review.
---

# Implement the intended outcome

Before changing anything, read the request and its owning issue from their sources, recover with HiveX the project decisions on its topic, and state the rules you apply, as the [`hivex` skill](../hivex/SKILL.md#recover-sources-before-deciding) requires. Apply settled scope, domain language and module boundaries. Ask only when evidence leaves a consequential decision open.

Before implementing against a retrieved rule, recover its governing context and relevant qualifications under the [shared context-reading method](../hivex/references/markdown.md#recover-enough-context-to-apply-a-rule). Check how the proposed behavior respects its scope, conditions, exceptions and replacements; a search passage alone may omit them. Reuse already inspected current sources rather than repeating retrieval.

Prefer existing capabilities or a direct solution over speculative layers and dependencies. When the ponytail plugin that `hivex init` installs is available, work under its `ponytail` skill: the smallest change that fully solves the task, once the code it touches is understood. Where its defaults differ from the project's decisions or this skill, those prevail. For a difficult bug, reproduce the failure, use a falsifiable hypothesis and observe what distinguishes causes before changing code; remove temporary diagnostics when finished.

Fix a defect where it arises, in the shared code or model that produces it, so every path that reaches it is fixed once; a guard at the symptom that leaves the cause in place is debt, not a fix. When the cause is the foundation itself, migrate to a sound one, in stages if it is large, instead of working around it. Fixing is the default: mark a deliberate limit where it lives with a `shortcut: <the limit>, <when to revisit it>` comment only when neither the expected load nor what the product asks reaches it today. Never use one for a defect of the project's own code, for validation at trust boundaries, error handling that prevents data loss, security, accessibility or the calibration real hardware needs, or, without the owner's agreement, for a limit the owner asked to remove. A dependency's defect already fixed upstream and awaiting release is guarded where the project meets it, with a regression test, as a shortcut revisited at that release. When to revisit is a concrete fact or measure, such as «past 10,000 rows»; «later» is none. The mark changes with the code and goes with the limit. `git grep -n 'shortcut:'`, leaving out the documentation that only mentions the mark, is the register, so no document keeps a list; the pull request names each shortcut it adds.

## Verify for value

TDD is optional and reserved for critical flows whose intended behavior is sufficiently defined. Clarify open behavior before freezing assumptions in tests. Even a critical flow does not require TDD if another verification approach is more useful.

Each test must protect an important behavior, meaningful invariant or demonstrated regression. Use observable interfaces and independent expected results; substitute external dependencies when necessary without mocking internal implementation details. Do not add tests merely to mirror helpers, files or structure. Judge failures against the intended contract before deciding whether code or tests need correction.

Run applicable repository checks and report actual results, the exact revision they ran on and material limits. A later change invalidates the results it affects, so rerun those on the final revision; otherwise repeat or broaden verification only when failures or unresolved concerns warrant it.

For visible interface changes, apply the project's platform/design guide and inspect the rendered result in the affected states. Reuse accepted components and references; a different screen or a passing UI test does not establish visual fidelity. Resolve an open visual direction before expanding it, without requiring a new prototype for a settled design.

When a change completes a vertical slice or another part of the work, its pull request also:

- updates the `implementation` state of the decisions the part delivers;
- states what data the part stores, such as files, caches, logs or third-party services, and when and how it is removed, including the platform cases in the project's language guide;
- deletes or archives documentation that now only repeats what the code expresses.

Before opening the pull request, review your own change as its review will, together with any failure modes the project's engineering guide adds; the reviewer checks the same list:

- Tell only history you have verified in Git, for example with `git log -S`.
- When the change adds two mechanisms, or one beside an existing one, check how they interact: whether one can produce an input the other rejects, and what happens then, once or for good.
- Prove a size or count bound with a test that builds the largest accepted input, rather than claiming it is far below the limit.
- Before deleting anything as unused, search for its consumers in code, documentation, scripts and configuration; verify yourself the candidates a tool or heuristic finds.
- When a sibling pull request merged after the branch started, review the combined result, not only the diff.
- Read your own diff line by line for what passing tests miss, such as zero taken as false, a missing `await`, a swallowed error, a copied wrong variable or an off-by-one at a boundary.
- Keep to the issue's scope: record residue where the project's tracker procedure says, or on the issue when it says nothing, instead of fixing it in passing, and when the fix belongs at another level, say so instead of adding a special case to shared code.
- Check that a shared order comes from the side that owns the state, not from clients' clocks, with explicit tie-breaks, and that anything delivered more than once is written idempotently.

Record durable decisions through `hivex-document`. Use `hivex-git` to commit, open the pull request and follow its CI under the project's Git procedure. Before integration, obtain an independent `hivex-review` of it under the project's engineering policy and resolve its findings on their merits: the reviewer finds faults, and judging each one, like the design, stays with you. Unless the project's review procedure sets another rule, a finding is real when you can write the scenario that reaches it with the current code, its steps and the wrong result, and, for code, a failing test shows it; for a written design, the scenario follows the design as written. Otherwise it is hypothetical, whatever its severity, and you answer it with that reason. When a round finds real faults in what the previous round added, stop the rounds and redesign from the cause of the whole class. Write the design down, with the cause, where it arises, what changes, what it removes and how it covers each open finding, and have it reviewed independently before coding it, settling its findings the same way. If the review of the code then finds real faults again in what was added, bring the change to the owner before another round.
