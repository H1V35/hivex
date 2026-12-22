---
title: "Independent review with report schema and coverage check (0.19.1)"
status: historical
created_at: 2026-10-03
archived_at: 2026-12-22
tags: [history, review, workflow]
source: https://github.com/H1V35/hivex/blob/7cc81d17d6447cbaa6cdb350001d08fc89276728/skills/hivex/assets/project/docs/procedures/independent-review.md
---

# Independent review with report schema and coverage check (0.19.1)

Up to 0.19.1 the foundation preferred a reviewer from another vendor, launched it with command recipes that kept traces in `.reviews/`, received a report under a [JSON schema](https://github.com/H1V35/hivex/blob/7cc81d17d6447cbaa6cdb350001d08fc89276728/skills/hivex/assets/project/docs/procedures/independent-review.schema.json) and checked that a pull request's list of decisions covered its diff. The [amendment of 2026-12-22](../../adr/0012-project-foundation-and-workflow.md#amendment-owner-2026-12-22-less-paperwork-and-a-simple-independent-review) replaces it with the [current procedure](../../../skills/hivex/assets/project/docs/procedures/independent-review.md).

The text below is quoted from the source revision, with its links pinned to it.

## Rules in the skills and tracker

`hivex-review`:

> Check that the pull request's list of the decisions it applies covers every area the diff touches, such as each changed behavior, module, document or procedure, and report an area without the decisions that govern it as a finding: any retrieval lifts the recovery hook's gate, whatever its topic, so only review checks coverage. Record in your verification the HiveX commands you ran in this session and the rules they established; a delta in the same session may rely on what it read there while those sources are unchanged.

`hivex-git`:

> The PR lists the decisions it applies, each in words with its document, line and the owner's date, under a heading in the tracker's language. That list covers every area the diff touches; a PR whose list leaves an area uncovered is not ready.

> Follow CI to an actual result and confirm the independent review covers the revision being integrated under the project's engineering policy, checked the decision list's coverage and names in its verification the HiveX commands the reviewer ran in the session that reviewed that revision.

The tracker procedure, where the review came before the pull request:

> Complete the relevant verification and independent review, then open a clear PR linked to its issue.

## Reviewer profiles

The engineering template:

> Prefer a reviewer from a different model vendor than the implementing agent, so the review does not share its blind spots. When none is available, use the same vendor in a new isolated session, and say so in the review record; never fall back silently. Record the project's reviewer profiles here and keep them current:
>
> | Implementing agent | Reviewer | Tool | Model | Effort |
> | --- | --- | --- | --- | --- |
> | Claude | Cross-vendor | Codex | `gpt-6.2-sol` | `xhigh` |
> | Codex or another OpenAI model | Cross-vendor | Claude Code | `claude-opus-5-5` | `xhigh` |
> | Any, when no other vendor is available | Same vendor, isolated | The implementer's tool | Its strongest model | Highest available |

HiveX's own engineering guideline:

> a read-only session that never saw the implementation, preferably from a different vendor. When Claude implements, review with Codex `gpt-6.2-sol` at `xhigh` effort; when Codex or another OpenAI model implements, review with Claude Code `claude-opus-5-5` at `xhigh` effort; when no other vendor is available, use the implementer's vendor in a new isolated session and state it in the review record. Confirm the effective profile in the reviewer's own session as the procedure describes, and record the review on the pull request.

## Procedure

> Run the independent review defined in [engineering](https://github.com/H1V35/hivex/blob/7cc81d17d6447cbaa6cdb350001d08fc89276728/skills/hivex/assets/project/docs/guidelines/engineering.md#independent-review) before integrating a pull request. The reviewer follows the `hivex-review` skill in a read-only session that never saw the implementation, reads the intended outcome from the tracker itself and returns a structured report.
>
> ## Choose the reviewer
>
> Use the first option available, in this order, and record which one ran:
>
> 1. **Cross-vendor**: a model from a different vendor than the implementing agent, so the review does not share its blind spots. When Claude implements, review with Codex; when Codex or another OpenAI model implements, review with Claude Code.
> 2. **Same vendor, isolated**: when no other vendor is available, a new session of the same vendor with no access to the implementation conversation. It still reads only the tracker, the diff and the repository.
>
> Use the reviewer profile recorded in engineering (tool, model and effort). Never fall back silently: the review record states the independence level and the profile that actually ran.
>
> ## Prerequisites
>
> - The branch is pushed and its issue, and its pull request when one is open, state the intended outcome. Dependency updates opened by a bot may have no issue: omit the issue capture and its check, and say in the prompt that the pull request has no issue. A review that runs before the pull request is opened captures only the issue, as the recipe below does.
> - The reviewer tool is installed and authenticated: `codex` or `claude`, plus `jq` and an authenticated `gh`.
> - `/.reviews/` stays ignored for local review traces.
>
> ## Run the review
>
> Capture the tracker first; the read-only sandbox may have no network access. An empty capture stops the run. Leave `PR` empty for a review that runs before the pull request is opened: the run then captures only the issue and keeps its evidence under the issue. Each full review keeps its captures, trace and report in its own directory, `$OUT`, so another full review of the same revision, after the reviewer's model changes or launched at the same time, keeps its own evidence.
>
> ```bash
> ISSUE=<issue> PR=<pr, or empty before the pull request> BASE=origin/main SHA=$(git rev-parse HEAD)
> OUT=$(mkdir -p ".reviews/${PR:-issue-$ISSUE}" &&
>   mktemp -d ".reviews/${PR:-issue-$ISSUE}/$(date -u +%Y%m%dT%H%M%SZ)-XXXXXX") ||
>   { echo "The review directory cannot be created; the review cannot start." >&2; exit 1; }
> REVIEW_BASE=$(git merge-base "$BASE" "$SHA") && echo "$REVIEW_BASE" > "$OUT/$SHA.base" ||
>   { echo "The merge base cannot be resolved; the review cannot start." >&2; exit 1; }
> gh issue view "$ISSUE" --json title,body,comments > "$OUT/issue.json"
> CAPTURES="$OUT/issue.json"
> if [ -n "$PR" ]; then
>   gh pr view "$PR" --json title,body,comments,reviews > "$OUT/pr.json"
>   CAPTURES="$CAPTURES and $OUT/pr.json"
> fi
> test -s "$OUT/issue.json" && { [ -z "$PR" ] || test -s "$OUT/pr.json"; } ||
>   { echo "A tracker capture is empty; the review cannot start." >&2; exit 1; }
> PROMPT="You are the independent reviewer for issue #$ISSUE${PR:+ (pull request #$PR)} in this repository.
> Follow .agents/skills/hivex-review/SKILL.md. Read-only: do not edit files, commit, push or comment
> on GitHub.
> Reviewed revision: $SHA, compared with its merge base: git diff $REVIEW_BASE..$SHA.
> Read the intended outcome yourself from the unedited tracker captures $CAPTURES, together with the
> diff and the repository's Markdown authorities.
> Recover with HiveX (search, relations, read) the decisions that govern the changed area yourself,
> check the diff against them and report any decision it ignores or contradicts as a finding.
> Read-only helpers may search for you where your harness allows; read each rule you check the diff
> against yourself, with read on the exact range. A locating search only orients: read the whole
> section of each rule you check, with its exceptions and replacements.
> Check that the pull request's list of the decisions it applies covers every area the diff touches,
> and report an uncovered area as a finding.
> Record each HiveX command you ran in the verification, with the rule it established.
> Report every actionable finding with severity, location, affected scenario, evidence and a concrete
> fix. Record the verification you ran and any material limit of the review. Do not restate the diff
> or add praise."
> ```
>
> With Codex (`-o` writes the report; `--json` keeps the full trace):
>
> ```bash
> codex exec -m <model> -c model_reasoning_effort=<effort> -s read-only --json \
>   --output-schema docs/procedures/independent-review.schema.json \
>   -o "$OUT/$SHA.json" - > "$OUT/$SHA.jsonl" <<< "$PROMPT"
> ```
>
> With Claude Code (`plan` mode cannot change files; the session ID allows a later delta review):
>
> ```bash
> SESSION=$(uuidgen | tr 'A-Z' 'a-z')
> claude -p --model <model> --effort <effort> --permission-mode plan --session-id "$SESSION" \
>   --json-schema "$(cat docs/procedures/independent-review.schema.json)" \
>   --output-format json "$PROMPT" > "$OUT/$SHA.claude.json"
> jq '.structured_output' "$OUT/$SHA.claude.json" > "$OUT/$SHA.json"
> echo "$SESSION" > "$OUT/$SHA.session"
> ```
>
> ## Confirm the profile that ran
>
> Check the effective profile before trusting the report:
>
> - Codex: read the session whose file name contains the thread ID, `ls ~/.codex/sessions/*/*/*/rollout-*-$THREAD.jsonl` with `THREAD=$(jq -r 'select(.type=="thread.started").thread_id' "$OUT/$SHA.jsonl")`. Every `turn_context` must show the recorded model, effort and a `read-only` sandbox. Codex may start helper sessions, such as an approvals reviewer with another model, whose files also mention the thread; they are not the review.
> - Claude Code: `modelUsage` in the JSON result names the model that answered; confirm it and that the command used `--permission-mode plan`. The result does not report the effective effort, and account or organization limits can lower the requested level, so record Claude's effort as requested and unverified unless those limits are known not to apply.
>
> ## Review later changes as a delta
>
> Resume the same session so the reviewer keeps its own context; refresh the tracker captures first if they changed. Do not restate its findings. When the reviewer's model has changed since that session, run a full review in a new session and directory instead, here and wherever this procedure resumes a session: a resumed session would rest on another model's reading of the earlier revisions. A delta writes into the `$OUT` of the session it resumes. The new revision's merge base is recorded as the first review's was. When it differs from the previous revision's, the delta also covers the full diff from the new base, which can show changes the diff between heads misses, and checks what that base brought in, the diff between the two bases, against the pull request's changes where both touch the same behaviour. When the previous revision has no recorded base, the delta says so.
>
> ```bash
> PREV_SHA=$SHA SHA=$(git rev-parse HEAD)
> REVIEW_BASE=$(git merge-base "$BASE" "$SHA") && echo "$REVIEW_BASE" > "$OUT/$SHA.base" ||
>   { echo "The merge base cannot be resolved; the delta cannot start." >&2; exit 1; }
> PREV_BASE=$(cat "$OUT/$PREV_SHA.base" 2>/dev/null || true)
> SCOPE="Review git diff $PREV_SHA..$SHA as a delta"
> [ "$REVIEW_BASE" = "$PREV_BASE" ] || SCOPE="The merge base moved from ${PREV_BASE:-a base not recorded} to
> $REVIEW_BASE. Review git diff $PREV_SHA..$SHA and the full diff git diff $REVIEW_BASE..$SHA as a
> delta, checking what the new base brought in${PREV_BASE:+ (git diff $PREV_BASE..$REVIEW_BASE)} against
> the pull request's changes where both touch the same behaviour,"
> DELTA="The branch now points at $SHA. $SCOPE under the same instructions and state whether each
> earlier finding is resolved."
> ```
>
> With Codex:
>
> ```bash
> codex exec resume "$THREAD" -m <model> -c model_reasoning_effort=<effort> \
>   -c 'sandbox_mode="read-only"' --json \
>   --output-schema docs/procedures/independent-review.schema.json \
>   -o "$OUT/$SHA.json" - > "$OUT/$SHA.jsonl" <<< "$DELTA"
> ```
>
> With Claude Code:
>
> ```bash
> claude -p --resume "$(cat "$OUT/$PREV_SHA.session")" --permission-mode plan \
>   --json-schema "$(cat docs/procedures/independent-review.schema.json)" \
>   --output-format json "$DELTA" > "$OUT/$SHA.claude.json"
> jq '.structured_output' "$OUT/$SHA.claude.json" > "$OUT/$SHA.json"
> cp "$OUT/$PREV_SHA.session" "$OUT/$SHA.session"
> ```
>
> ## Review a written design
>
> When review rounds stop because one found real faults in what the previous round added, as `hivex-implement` says, the redesign is reviewed before it is coded. Review it as a delta does, in the same session or, after a change of the reviewer's model, in a new one given the open findings. Instead of a diff, give the path and SHA-256 of the written design and the revision of the code it changes, and ask for its faults against the rules and the code and whether it removes the cause of each open finding. A design changed to settle findings is reviewed again before it is coded. Write its report and trace beside the session's others under another name, such as `$OUT/design-$(date -u +%Y%m%dT%H%M%SZ).json`, so that no revision's report is replaced. Settle its findings as [Verify and record](https://github.com/H1V35/hivex/blob/7cc81d17d6447cbaa6cdb350001d08fc89276728/skills/hivex/assets/project/docs/procedures/independent-review.md#verify-and-record) says before coding.
>
> ## Check a list the review did not see
>
> A review that ran before its pull request was opened could not check the pull request's list of the decisions it applies, and a review no longer covers that list once it changes without a new commit. In both cases, capture the pull request and resume the same session, unless the reviewer's model has changed as [above](https://github.com/H1V35/hivex/blob/7cc81d17d6447cbaa6cdb350001d08fc89276728/skills/hivex/assets/project/docs/procedures/independent-review.md#review-later-changes-as-a-delta), asking it to check the current list against the full diff it reviewed, from the merge base recorded with that revision's review. Each check keeps its capture and report under its own name, so the earlier ones stay, and the latest one covers the list being merged when its capture holds that list.
>
> ```bash
> STAMP=$(date -u +%Y%m%dT%H%M%SZ) PR=<pr>
> CAPTURE="$OUT/$SHA.coverage-$STAMP.pr.json"
> test -s "$OUT/$SHA.base" && gh pr view "$PR" --json title,body,comments,reviews > "$CAPTURE" &&
>   test -s "$CAPTURE" ||
>   { echo "The reviewed base or the pull request capture is missing; the check cannot start." >&2; exit 1; }
> CHECK="Pull request #$PR is captured in $CAPTURE. Under the same instructions, check that its list
> of the decisions it applies covers every area of git diff $(cat "$OUT/$SHA.base")..$SHA, which you
> reviewed."
> ```
>
> With Codex:
>
> ```bash
> codex exec resume "$THREAD" -m <model> -c model_reasoning_effort=<effort> \
>   -c 'sandbox_mode="read-only"' --json \
>   --output-schema docs/procedures/independent-review.schema.json \
>   -o "$OUT/$SHA.coverage-$STAMP.json" - > "$OUT/$SHA.coverage-$STAMP.jsonl" <<< "$CHECK"
> ```
>
> With Claude Code:
>
> ```bash
> claude -p --resume "$(cat "$OUT/$SHA.session")" --permission-mode plan \
>   --json-schema "$(cat docs/procedures/independent-review.schema.json)" \
>   --output-format json "$CHECK" > "$OUT/$SHA.coverage-$STAMP.claude.json"
> jq '.structured_output' "$OUT/$SHA.coverage-$STAMP.claude.json" > "$OUT/$SHA.coverage-$STAMP.json"
> ```
>
> ## Verify and record
>
> - Check that the report's verification names the HiveX commands the reviewer ran in this session, with the rules they established, and that it checked the decision list's coverage, or that a later [check](https://github.com/H1V35/hivex/blob/7cc81d17d6447cbaa6cdb350001d08fc89276728/skills/hivex/assets/project/docs/procedures/independent-review.md#check-a-list-the-review-did-not-see) did for the list being merged. A report without them is incomplete: ask for that recovery in a delta. A delta in the same session may rely on what it read there while those sources are unchanged.
> - The reviewer can be wrong, so check every finding, whatever its severity, against the sources and the code before applying or rejecting it, and record that check with its disposition. Reject a finding the check shows false, with that evidence. A finding is real only when the scenario that reaches it with the current code is written, its steps and the wrong result, and, for code, a failing test shows it; for a [written design](https://github.com/H1V35/hivex/blob/7cc81d17d6447cbaa6cdb350001d08fc89276728/skills/hivex/assets/project/docs/procedures/independent-review.md#review-a-written-design), the scenario follows the design as written. Otherwise it is hypothetical, whatever its severity, and is rejected with that reason. Apply every real one, and keep its failing test as a regression check when it protects meaningful behavior. The reviewer finds faults; the judgement of each finding belongs to the agent responsible for the change.
> - Record the review on the pull request: independence level, tool, model and effort; reviewed revisions; verdict; each finding with its disposition; and the reviewer's limits. Note checks it could not run, such as CI in a sandbox without network, and their actual results.
> - The pull request comment is the durable record; `.reviews/` is local evidence that may be deleted once the pull request is merged.
> - Review does not grant merge or publication permission.
>
> ## Relationships
>
> - Implements [Engineering](https://github.com/H1V35/hivex/blob/7cc81d17d6447cbaa6cdb350001d08fc89276728/skills/hivex/assets/project/docs/guidelines/engineering.md#independent-review): operates the reviewer profile and independence order recorded there.
