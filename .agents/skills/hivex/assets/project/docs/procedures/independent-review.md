---
title: "Independent review"
status: draft
created_at: 2026-10-03
updated_at: 2026-12-22
tags: [workflow, review, agents]
---

# Independent review

Before integrating a pull request, launch a clean read-only session that did not write the change, with the profile recorded in [engineering](../guidelines/engineering.md#independent-review), and a short brief:

```text
Independently review pull request #<pr> for issue #<issue>, following the hivex-review skill.
Revision <sha>, compared with its merge base with <base>. Read-only: do not edit, commit, push or comment.
```

- **Later changes:** the same session reviews what changed since the revision it reviewed. When that session is gone or the profile's model has changed, a new one reviews the whole change.
- **Written design:** any design or strategy for a problem in the code can be reviewed the same way before it is coded, giving its issue and path instead of a revision, and the redesign `hivex-implement` asks for always is. The reviewer also recommends an option with its reason; the decision stays with its author. A screen's visual design follows `hivex-design` instead.
- **Findings:** the reviewer can be wrong. The agent responsible for the change checks every finding, whatever its severity, against the sources and the code, and judges it as `hivex-implement` says: it fixes the cause of each real one and answers the rest with the evidence or reason.
- **Record:** one short comment for each round on the pull request, or on the issue when there is none yet, with the reviewed revision, the findings and what was done with each.

Review does not grant merge or publication permission.

## Relationships

- Implements [Engineering](../guidelines/engineering.md#independent-review): operates the review and the reviewer profile recorded there.
