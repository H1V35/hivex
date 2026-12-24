---
title: "HiveX guide"
status: accepted
created_at: 2026-09-17
updated_at: 2026-12-24
tags: [cli, retrieval, adoption]
---

# HiveX guide

HiveX is an AI-first CLI for agents and people. The principal agent reasons and implements; HiveX supplies reusable workflow skills and deterministic retrieval of repository Markdown. No command invokes a model or requires a persistent knowledge database.

## Install the CLI

HiveX is one executable with the six skills, the project foundation and the language templates built in; it needs no Node.js, Bun, npm, model credentials or Codex process. Each release `vX.Y.Z` on [GitHub Releases](https://github.com/H1V35/hivex/releases) provides prebuilt archives for macOS, Linux and Windows: `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc`. Each archive, `hivex-vX.Y.Z-<target>.tar.gz` (`.zip` on Windows), contains the executable, `LICENSE` and `THIRD-PARTY-NOTICES.txt`, and has a `.sha256` checksum file beside it. Download yours from the Releases page or with the GitHub CLI, check it and put `hivex` (`hivex.exe` on Windows) on your `PATH`:

```sh
gh release download v0.21.0 --repo H1V35/hivex --pattern "*aarch64-apple-darwin.tar.gz*"
shasum -a 256 -c hivex-v0.21.0-aarch64-apple-darwin.tar.gz.sha256
tar -xzf hivex-v0.21.0-aarch64-apple-darwin.tar.gz
```

The macOS executables are not notarized, and a browser download is quarantined; remove that attribute with `xattr -d com.apple.quarantine hivex` after checking the archive, or download with `gh` or Cargo instead. Alternatively, build and install a release with Cargo. Cargo compiles with the toolchain rustup selects where the command runs, not with the tag's `rust-toolchain.toml`, and HiveX declares no minimum Rust version, so name the release that file pins with `+<release>`, as below for this tag; rustup installs it if it is missing, unless its automatic installation is disabled, in which case run `rustup toolchain install <release>` first. `--force` replaces an installed version:

```sh
cargo +1.100.0 install --git https://github.com/H1V35/hivex --tag v0.21.0 --locked hivex --bin hivex --force
```

Then run `hivex init` in the project root. Versions up to 0.11.1 were installed from the npm package `@h1v35/hivex`, now deprecated; existing projects [migrate from npm](#migrate-from-npm).

## Pin the release

`hivex.json` can pin the release a project uses with `version`, in `MAJOR.MINOR.PATCH` form:

```json
{
  "version": "0.21.0",
  "include": ["docs/**/*.md"]
}
```

`init` writes the installed version when it creates `hivex.json`, and fails with `VERSION_MISMATCH` (details `installed` and `pinned`) before writing anything when the project pins another release. `update` adds the pin to an existing `hivex.json` or moves it forward to the installed release, reported as `hivex.json` in `updated`; it fails with `VERSION_MISMATCH` rather than move the pin back. All other commands except [`hook`](#enforce-recovery-with-host-hooks), which reads no pin, keep working and add `"versionWarning":{"installed":…,"pinned":…,"install":…}` to their result, where `install` is the command that installs the pinned release, `cargo install --git https://github.com/H1V35/hivex --tag vX.Y.Z --locked hivex --bin hivex --force`. It names no Rust release, because the installed executable does not know which one the pinned tag's `rust-toolchain.toml` names; add it as `+<release>`, as in [the Cargo installation](#install-the-cli). A missing pin imposes nothing; an invalid one fails with `INVALID_CONFIG`.

Commit `hivex.json` so collaborators and agents use the same release. The guide for a pinned release is `https://github.com/H1V35/hivex/blob/vX.Y.Z/docs/guide.md`; `hivex --help` lists the installed command contract. `hivex --version` prints the installed release as `{"application":"hivex","version":"X.Y.Z"}`, whatever the project pins.

## Initialize a project

`init [--root <project>]` prepares missing foundation documents, a source configuration [pinned](#pin-the-release) to the installed release, a brief `AGENTS.md` and the six skills built into the executable. It copies each skill completely into `.agents/skills/<name>/`: its `SKILL.md`, `references/` and `assets/`, including the project foundation under `hivex/assets/project/` and the language templates under `hivex/templates/`, so the skills' relative links keep working. It writes the same copy into `.claude/skills/<name>/`, because Claude Code loads project skills only from `.claude/skills`. The project commits both, so every clone and worktree has the skills on macOS, Linux and Windows without a further step. It does not create `CLAUDE.md`: Claude Code 2.1.277 and later reads `AGENTS.md` natively when no `CLAUDE.md`, `.claude/CLAUDE.md` or `CLAUDE.local.md` exists in the working directory or above it. Where that support is [unavailable](https://code.claude.com/docs/en/memory#when-agents-md-support-is-unavailable), such as older versions, the first session after upgrading or Amazon Bedrock and disabled-telemetry sessions before 2.1.281, keep a project-owned `CLAUDE.md` containing `@AGENTS.md`; `init` preserves an existing `CLAUDE.md`. It creates missing foundation and skill files and never changes existing ones, preserving configuration, custom skills and historical runtime state; the one exception is the [skills section](#the-skills-section-of-agentsmd) of `AGENTS.md`. The executable is self-contained, so a standalone copy works anywhere. Unsafe destination paths, symlinked destinations and symlink parents fail before writes. Newly created Markdown under `docs/` retains its template title and provisional status and gets `created_at` for its UTC creation day; source-template update/archive dates are not copied. Agent entrypoints remain plain Markdown. Existing document dates and contents are preserved. Version 0.10.0 adds the independent review procedure and the self-hosted runner pool procedure for private repositories. Version 0.10.1 stops creating `CLAUDE.md` while preserving an existing one, and appends the `/.hivex/` ignore rule only when it is absent as an exact line after the file's last negation, so a rule already present mid-file is not duplicated. Version 0.11.0 reports write failures as `INIT_WRITE_FAILED` instead of `READ_FAILED` and determines the UTC creation day without an external process.

Initialization is a starting point. The responsible agent completes the project's purpose, vocabulary and scope from evidence and owner decisions, maps current authorities and preserves useful history. The [Markdown foundation](../skills/hivex/references/markdown.md) and [language-template catalogue](../skills/hivex/templates/README.md) guide adoption. Installing a release does not replace an existing project's owner policy.

New installations ignore `.hivex/` as retained local state; `init` appends that final rule when it is missing, matching the file's line endings. Commit the skill copies in `.agents/skills/` and `.claude/skills/`. Earlier releases linked `.claude/skills/<name>` to the copy in `.agents/skills/` on each machine and ignored the links with `/.claude/skills/hivex*`, so new clones and worktrees lacked the skills in Claude Code. [`update`](#update-a-project) replaces the links with copies and removes that exact rule wherever it appears; `init` leaves both, so a kept link never becomes visible to Git ([#244](https://github.com/H1V35/hivex/issues/244)); a link an earlier version committed becomes a directory the project commits in its place. Previously tracked graph files remain tracked until the project deliberately preserves and retires them; `init` neither deletes nor untracks them. Existing nested ignore files are preserved.

### The skills section of `AGENTS.md`

`AGENTS.md` carries a section, between `<!-- hivex:skills -->` and `<!-- /hivex:skills -->`, stating which HiveX skill each kind of work loads: `hivex-design` with the project's design guide and the platform's interface guidelines for anything people see, `hivex-implement`, `hivex-document`, `hivex-review` and `hivex-git` for their work, `hivex` for every task's sources, every agent recovering what has been decided on the topic before acting and listing in words the rules it applies, with briefs carrying that list and pull requests only the decisions specific to their change, read-only helpers that may search and quote verbatim while the agent rereads the rules it applies, and delegated work following the section. `init` writes it into a new entrypoint and adds it to an existing one that lacks it, in the file's line endings: before a final `## Relationships` section, which stays last, or else at the end. `update` replaces what lies between the markers with the installed release's section. The rest of the file stays the project's. A lone or misordered marker fails with `INVALID_AGENTS` before any write; a file that is not UTF-8 text is left unchanged. Version 0.14.0 adds the section ([#230](https://github.com/H1V35/hivex/issues/230)); version 0.15.0 adds the recovery before acting ([#258](https://github.com/H1V35/hivex/issues/258)); version 0.16.4 adds the read-only helpers ([#269](https://github.com/H1V35/hivex/issues/269)).

`init` also installs the [ponytail](https://github.com/DietrichGebert/ponytail) plugin (MIT) in each host whose CLI is on `PATH`. It first runs `claude plugin list --json` or `codex plugin list --marketplace ponytail --json`, because without a marketplace Codex downloads its whole remote catalog, which can take minutes ([#288](https://github.com/H1V35/hivex/issues/288)); when `ponytail@ponytail` is listed it changes nothing, because installing again would replace Codex's copy and re-enable a plugin the owner disabled. Otherwise it runs `claude plugin marketplace add DietrichGebert/ponytail` and `claude plugin install ponytail@ponytail`, or `codex plugin marketplace add DietrichGebert/ponytail` and `codex plugin add ponytail@ponytail`. Each host stops at its first failing step. Every command, the listing included, has two minutes to end its output and exit; past them HiveX moves on, stops collecting its output and tries to stop it with what it started, killing its process group on Unix and its process tree with `taskkill` on Windows, so a host CLI that hangs does not hold `init` or `update` with it ([#300](https://github.com/H1V35/hivex/issues/300)). The owner accepted two limits on Unix, where the host runs in its own process group: Ctrl-C stops HiveX but not the host's command, and a process the host detaches into another session keeps running (2026-12-10). A reader waiting on a pipe such a process keeps open and quiet ends when it writes, closes the pipe or HiveX exits. The report's `plugins` entries are `current` when ponytail is installed (already or now), `missing` when the CLI is not installed, `timedOut` when a step passed that limit and was stopped, `stillRunning` when it passed the limit and the stop could not be confirmed, because the `kill` or the system's `taskkill` that stops it could not run, as on Windows without an absolute `SystemRoot`, or failed, or the host was not reaped, and `failed` when a step fails; file results are unaffected and the exit code stays 0. The plugin hooks need Node.js; Codex asks to trust them in `/hooks`, and running apps load updates after a restart. Contract tests replace both CLIs with recording stand-ins and otherwise run with an empty `PATH`, so they never touch real installations; `HIVEX_HOST_COMMAND_LIMIT_MS` shortens the limit, in milliseconds, so they can reach it with the release executable (owner, 2026-12-10).

## Update a project

`update [--root <project>]` brings what HiveX manages to the installed release and never creates or changes project files other than the pin in `hivex.json` and the [skills section](#the-skills-section-of-agentsmd) of `AGENTS.md`. It makes the skill files in `.agents/skills/` and `.claude/skills/` identical to the installed release, reporting changed files in `updated` and missing ones in `created`, restores the managed ignore rule as `init` does, removes the former link rule, makes the skills section of an existing `AGENTS.md` current, reporting the file in `updated` when it changes, and [moves the pin forward](#pin-the-release). A former npm link at `.agents/skills/<name>`, pointing into `node_modules`, is replaced with a copy: the directory is reported in `updated` and its files in `created`. Claude's former link at `.claude/skills/<name>` to the copy in `.agents/skills/<name>`, a symlink or, on Windows, a directory junction, is replaced the same way; a link that points elsewhere is the project's and is reported in `preserved`. It then brings the ponytail plugin to its latest release with idempotent steps: `claude plugin marketplace add DietrichGebert/ponytail`, `claude plugin marketplace update ponytail`, `claude plugin install ponytail@ponytail` and `claude plugin update ponytail@ponytail`; `codex plugin marketplace add DietrichGebert/ponytail`, `codex plugin marketplace upgrade ponytail` and `codex plugin add ponytail@ponytail`. Its report has the same shape as `init`, with `"command":"update"` and `current` for each host whose steps all succeeded. Both reports also list in `hooks` whether each host the project uses registers the [recovery hook](#enforce-recovery-with-host-hooks), recommending its configuration when it does not. After installing a new release, run `hivex update` and commit the changed skill files in both directories, `.gitignore` and `hivex.json`.

`.agents/.hivex-managed.json` records the skill files HiveX installed in both directories, and Claude's links in projects an earlier release prepared. `update` removes those a newer release no longer provides, listing them under `removed`; in projects initialized before the inventory existed, only the bundled skill files and links that are present count as managed, so other skills, even with a `hivex` prefix, are kept. `init` removes nothing and keeps recording what an earlier release installed. An inventory listing paths outside `.agents/skills/<skill>/` or `.claude/skills/<skill>` fails with `INVALID_CONFIG`.

Version 0.20.0 simplifies the independent review ([#314](https://github.com/H1V35/hivex/issues/314)). `update` removes the review report schema from the skill copies. In a project that adopted the earlier procedure it leaves `docs/procedures/independent-review.md`, `docs/procedures/independent-review.schema.json` and the `/.reviews/` ignore rule, which are the project's: adopt the [new procedure](../skills/hivex/assets/project/docs/procedures/independent-review.md) and the reviewer profile in the project's engineering guideline, then delete the schema, the rule and the local traces.

Version 0.18.0 removed extensions ([#282](https://github.com/H1V35/hivex/issues/282)). A `hivex.json` that still lists `extensions` fails with `INVALID_CONFIG` in the source commands and in `init` and `update`, which write nothing, because the inventory records the skills an extension installed and `update` would remove them.

## Enforce recovery with host hooks

The skills state the [recovery rule](#recover-context): every agent recovers what has been decided on its topic before acting. `hivex hook` lets Claude Code or Codex enforce it. Registered on the host's lifecycle hooks, it reads the event on stdin and:

- adds the rule to the context of each session (`SessionStart`) and subagent (`SubagentStart`);
- records, after a shell call (`PostToolUse`) that runs `hivex search`, `hivex read` or `hivex relations`, that the session or subagent has recovered;
- denies (`PreToolUse`) edits, agent and workflow launches, the MCP tools the project's matcher sends it, `git commit` and `gh pr create` until it has, with a reason naming the command to run; reads, searches and every other command go ahead;
- forgets that record after a compaction (`PostCompact`, or `SessionStart` with source `compact` or `clear`), and removes the session's records when it ends (`SessionEnd`).

A shell command counts by the program each of its simple commands runs, split at `;`, `&&`, `||`, `|`, `&`, parentheses and line breaks outside quotes and leaving out comments and here-document bodies. It is the program after any variable assignments, the shell words a command follows (`if`, `then`, `elif`, `else`, `while`, `until`, `do`, `!` and `{`) and `env`, `command`, `exec`, `time`, `nohup`, `sudo`, `timeout`, `gtimeout` or a command proxy, `rtk`, `rtk bypass` or `rtk proxy`, with their options. `cd <dir> && hivex search …`, `timeout 60 hivex search …`, a command inside a loop, a path to the executable and a quoted Windows path count; the same words in an argument, a comment or a here-document, such as `rg 'git commit' docs` or `echo hivex search`, do not. A command substitution inside double quotes is part of its argument and does not count. Because a `#` is not always a comment, a `git commit` or `gh pr create` written after a separator inside one, as in `ls # then; git commit`, is still denied. A script passed to another shell, as in `bash -c '…'`, is not inspected. The hook sees the command line, not which of its parts ran, so a retrieval command in a branch the shell skipped, such as after a `cd` that failed, still counts.

In Claude Code each subagent recovers on its own, because its events carry its `agent_id`. Codex gives subagent hooks the parent's session id and documents no agent id for tool events, so there the gate is per session: a subagent shares its parent's record, and the hook uses an agent id if Codex sends one. The hook reads only documented input fields and never the transcript, whose format Codex documents as not a stable interface for hooks. A record is an empty file in `hivex-hook` under the user's temporary directory, named by hashes of the session and agent ids; it holds no command, path or content. On Unix the hook creates that directory with mode 0700 and uses it, to check, write or remove a record, only while it is a directory no one else can write, never a link. A new recovery replaces the record by renaming a fresh file over it, so a check running at the same time never finds it missing. Every check first writes and removes a probe, so storage where a record could not be written or removed lets the call through with a warning instead of denying it or trusting a record a compaction failed to remove. If a compaction cannot remove the record, the hook warns; the record then counts again once the storage is writable, until the session recovers or ends. Records older than a week are removed when a session starts or ends, and nothing else in the directory is touched.

An input the hook does not recognise lets the call through with a [warning](#when-the-hook-cannot-apply-the-rule), so a change in a host's format never locks a session out: one that is not a hook event or is larger than 8 MiB, one without `session_id`, an unknown event or tool, a gated tool without its documented input fields (`file_path` and `content` for `Write`; `file_path`, `old_string` and `new_string` for `Edit`; `notebook_path` for `NotebookEdit`; `prompt` and `description` for `Agent`; `command` for a shell or `apply_patch`; an object for `Workflow`, `spawn_agent` or an MCP tool, whose fields are not documented), or a record directory it cannot use. An input over 8 MiB is read to its end and dropped, so the host can finish writing it, and that answer takes longer with its size: about 0.2 s for 64 MiB. The hook denies only a recognised, well-formed call without a record. It prints nothing when it has nothing to say, and otherwise the host's hook JSON; it does not read the project's pin. An answer takes a few milliseconds, including starting the process, and uses no network.

The kit is opt-in, and HiveX never writes a host's settings. `init` and `update` read the project settings of each host whose directory the project has, `.claude/` or `.codex/`; `init` writes HiveX's skills into `.claude/skills/`, so Claude Code is always listed. The report's `hooks` lists each host as `registered` when its settings run `hivex hook` on every event below as a synchronous `command` handler, either exactly `hivex hook`, with any path to the executable, read by the handler's `shell` (Bash by default, and on Windows, where Claude Code uses PowerShell without Git Bash, by both; PowerShell runs a quoted path only after `&`), or Claude Code's exec form (`"command": "hivex", "args": ["hook"]`), without an `if` condition and letting the call go ahead if it fails, with matchers covering the values the kit needs and, for Claude Code's gate, `onFailure: "continue"`. Matchers are read as the host reads them: Claude Code compares one of only letters, digits, `_`, `-`, spaces, `,` and `|` as a list of exact names separated by `|` or `,`, and tests any other as a regular expression, as Codex tests every matcher. Otherwise it is `recommended` with the `missing` events, the `configuration` to merge, the `file` to merge it into and the `steps`, also when Claude Code's `disableAllHooks` turns off every hook, whose settings file is then in `disabledBy` and whose removal comes first in `steps`; or `unverified` when a settings file HiveX does not parse, listed in `unread`, names the hook; its `steps` then say to check and complete that registration rather than add a second one the host would also run. Every state gives the host's `documentation` and, in `mcp`, how to gate the project's MCP servers, and Codex's a `note` on how far it is verified. A registration whose `PostToolUse` cannot see the shell would deny every edit, so it stays `recommended`. Claude Code's `.claude/settings.json` and `.claude/settings.local.json` and Codex's `.codex/hooks.json` are read; a Codex `.codex/config.toml` is only searched for the hook, and settings outside the project, such as a user's own, are not read.

Install a release that has `hook` on `PATH` before registering it. An older `hivex` answers `hook` with an error, which both hosts treat as a failed hook that does not block the call, so the rule goes unenforced until the binary is updated. A session that recovered before the kit was registered has no record and is denied once; running a retrieval command records it.

For Claude Code ([hooks reference](https://code.claude.com/docs/en/hooks)), merge this into `.claude/settings.json`, keeping its other settings and hooks; Claude Code runs project hooks once the workspace is trusted. `onFailure`, read by Claude Code 2.1.295 and later, keeps a failed gate from blocking the call on Windows without Git Bash:

```json
{
  "hooks": {
    "SessionStart": [{ "hooks": [{ "type": "command", "command": "hivex hook", "timeout": 10 }] }],
    "SubagentStart": [{ "hooks": [{ "type": "command", "command": "hivex hook", "timeout": 10 }] }],
    "PreToolUse": [
      {
        "matcher": "Edit|Write|NotebookEdit|Agent|Workflow|Bash|PowerShell",
        "hooks": [{ "type": "command", "command": "hivex hook", "timeout": 10, "onFailure": "continue" }]
      }
    ],
    "PostToolUse": [
      { "matcher": "Bash|PowerShell", "hooks": [{ "type": "command", "command": "hivex hook", "timeout": 10 }] }
    ],
    "PostCompact": [{ "hooks": [{ "type": "command", "command": "hivex hook", "timeout": 10 }] }],
    "SessionEnd": [{ "hooks": [{ "type": "command", "command": "hivex hook" }] }]
  }
}
```

For Codex ([hooks](https://learn.chatgpt.com/docs/hooks)), merge this into `.codex/hooks.json`, then review and trust the hooks in `/hooks`; Codex skips hooks it has not trusted. Codex reports its edits as `apply_patch` and its agent launches as `spawn_agent`. This configuration is verified against Codex's documentation only, not in a Codex session, and its gate is per session as described above:

```json
{
  "hooks": {
    "SessionStart": [{ "hooks": [{ "type": "command", "command": "hivex hook", "timeout": 10 }] }],
    "SubagentStart": [{ "hooks": [{ "type": "command", "command": "hivex hook", "timeout": 10 }] }],
    "PreToolUse": [
      {
        "matcher": "^(Bash|apply_patch|spawn_agent)$",
        "hooks": [{ "type": "command", "command": "hivex hook", "timeout": 10 }]
      }
    ],
    "PostToolUse": [{ "matcher": "^Bash$", "hooks": [{ "type": "command", "command": "hivex hook", "timeout": 10 }] }],
    "PostCompact": [{ "hooks": [{ "type": "command", "command": "hivex hook", "timeout": 10 }] }],
    "SessionEnd": [{ "hooks": [{ "type": "command", "command": "hivex hook" }] }]
  }
}
```

Both `PreToolUse` matchers gate the host's own editing tools. MCP servers can write files or change a project too, and both hosts name their tools `mcp__<server>__<tool>`; Claude Code names a plugin's server's tools `mcp__plugin_<plugin>_<server>__<tool>`. A project therefore adds the tools of its MCP servers that write or change state to the gate's matcher, by the names its host reports: `Edit|Write|NotebookEdit|Agent|Workflow|Bash|PowerShell|mcp__<server>__<tool>` in Claude Code, or `^(Bash|apply_patch|spawn_agent|mcp__<server>__<tool>)$` in Codex. The hook denies any MCP tool that reaches the gate, with a name of that shape and an object input, until the session has recovered, so read-only MCP tools stay out of the matcher; a `*` matcher gates every MCP tool. A matcher that lists MCP tools as well still counts as registered.

The hook is a guardrail, not proof of a good recovery: any retrieval command satisfies it, whatever its topic, and a host may run some tools outside its hooks. Review therefore covers what the hook cannot: the reviewer recovers the decisions that govern the change itself and checks the diff against them, as `hivex-review` says. Contract tests run the hook with inputs taken from both hosts' documentation. The owner accepted three of the limits above as the kit's behavior on 2026-11-26 ([ADR 0012](adr/0012-project-foundation-and-workflow.md#enforce-it-with-an-opt-in-hook)): Codex's per-session gate, a retrieval that counts by its command line, and a record a compaction could not remove that counts again once its storage is writable.

### When the hook cannot apply the rule

When the hook lets a call through because it cannot apply the rule, it says why to the person in `systemMessage` and to the agent in `additionalContext`, so neither takes the call for one the rule allowed. The agent gets it on the events both hosts document `additionalContext` for, `SessionStart`, `SubagentStart`, `UserPromptSubmit`, `PreToolUse` and `PostToolUse`, and, when Claude Code runs the hook, also on `UserPromptExpansion`, `PostToolUseFailure`, `PostToolBatch` and `PostModelSwitch`; at the start of a session or subagent the warning follows the reminder. Any other event gets `systemMessage` alone: `Stop` and `SubagentStop`, where Claude Code's context would continue the turn, `PostCompact` and `SessionEnd`, which have no channel to the agent, and an input that names no event. Claude Code discards a `PostCompact` hook's `systemMessage`, so there a compaction whose record the hook could not remove shows only in the failure record.

Each failure is recorded in the user's `hook-failures.jsonl`: in `%LOCALAPPDATA%\hivex\` on Windows, `~/Library/Logs/hivex/` on macOS and `$XDG_STATE_HOME/hivex/`, by default `~/.local/state/hivex/`, elsewhere. It is the user's, not a project's, because the hook answers events from any project. A line holds the UTC `time`; the `host`, `claude`, `codex` or `unknown` when the input does not show it; the `event` when it is one named in this section, otherwise `null`; a stable `reason`; and a hash of the `session`. It never holds a command, path, tool input or other text from the session. The reasons are `input-too-large`, `not-a-hook-event`, `no-session-id`, `unknown-event`, `no-tool-name`, `no-shell-command`, `unknown-tool`, `missing-tool-fields`, `marker-storage-unusable` and `compaction-record-kept`. When a line would take the file past 64 KiB, the file becomes `hook-failures.1.jsonl`, replacing the one before, and a new one starts, so the record keeps two files of about 64 KiB at most. The hook takes no lock, so failures at the same moment can take a file a line or two past that size, or rotate twice and keep only the newer lines. A failure the hook cannot record still goes ahead with its warning.

`hivex hook --failures` prints the record's `log` path, its `total`, the count for each of its `reasons` and its 20 newest entries in `recent`, newest first, so a failure that repeats, such as a host changing its input format, is noticed. Moving `hook-failures.jsonl` and `hook-failures.1.jsonl` to the Trash clears it. Version 0.16.0 added the warning to the agent and the record ([#261](https://github.com/H1V35/hivex/issues/261)); 0.16.1 reduces the record to that line and that new file, and the report no longer has `skipped` or `problems` ([#263](https://github.com/H1V35/hivex/issues/263)).

## Select sources

Documents need no Git repository or committed revision. Keep them at their real project, package or module scope. Optional `hivex.json` selects relative Markdown globs:

```json
{
  "include": ["docs/**/*.md", "packages/**/*.md"],
  "exclude": ["docs/generated/**"],
  "archive": ["docs/archive/**/*.md"]
}
```

Without configuration, HiveX selects Markdown under the project. Dependencies, Git metadata, generated directories (`vendor`, `dist`, `build`, Rust `target`), private dot directories and retained state are skipped. Explicit include/archive patterns can name generated documentation directories when that scope is intended. Explicit documentation directories can be selected; symlinks, protected directories and scope escapes are rejected. Only the directories an include or archive pattern can reach, and no `exclude` pattern ending in `/**` covers, are opened: an unreadable one among them, or a symlink whose path could hold selected sources, is a warning that makes coverage partial, and anything elsewhere is not. A pattern with a `/` inside `{…}` counts as reaching every directory; write its alternates as separate patterns to narrow it. `exclude` wins over `archive`. The old `history` configuration field remains compatible; specifying both `history` and `archive` is invalid. Legacy `collections` configuration requires migration. Archive membership marks history explicitly rather than changing what its original status meant.

Patterns treat `/` as a separator: `*`, `?` and character classes never match it. Outside `{…}` alternates, `**` spans directories only as a whole path component, as in `docs/**/*.md`; inside a component, as in `docs**b.md`, it is two `*` and does not cross `/`. Each alternate is parsed on its own, so one that starts with `**/` spans directories even when text precedes the braces: `docs{**/,tmp/}README.md` selects `docs/adr/README.md` and also `docsREADME.md`. Version 0.18.0 moves to `globset` 0.4.22, which changes three things for patterns with brackets or nested alternates ([#288](https://github.com/H1V35/hivex/issues/288)):

- A character class no longer matches `/`, negated ones included, so `docs/a[!x]b.md` stops selecting `docs/a/b.md`.
- `[[:name:]]` names an ASCII POSIX class, such as `[[:alpha:]]` or `[[:digit:]]`. An unknown name can change selection too: `docs/[[:bogus:]].md` now selects `docs/[.md`, and `docs/[[:bogus:].md` leaves its class open, which makes `hivex.json` invalid. Review any pattern whose brackets contain `[:`.
- Alternates nested more than 100 deep make `hivex.json` invalid.

Patterns without brackets or deeply nested alternates select the same files.

## Recover context

Start from the documentation map and the authority for the task:

```sh
hivex sources --limit 20
hivex search "cache access revocation" --locate
hivex relations docs/policy.md --direction both
hivex read docs/policy.md --from 20 --to 45
```

All operations use current working-copy sources without model calls or graph/SQLite-state access. Every command prints one JSON value: its result on stdout, or `{"error": {...}}` on stderr with exit code 1. The exception is [`hook`](#enforce-recovery-with-host-hooks), which answers its host and prints nothing when it has nothing to say. Invalid arguments, including unknown options, missing option values and non-UTF-8 arguments, return `INVALID_ARGUMENT`. Version 0.11.0 unifies that code; earlier versions returned `READ_FAILED` for some unknown options and aborted on non-UTF-8 arguments. Read scope, conditions, exceptions and replacements. A preview, search match, empty navigation result or accepted label does not establish applicability. Follow relevant indirect relationships by querying and reading the next document. Reuse visited versions/ranges to avoid reading cycles. Every agent recovers this way before acting, as the [`hivex` skill](../skills/hivex/SKILL.md#recover-sources-before-deciding) states: each task starts with focused `search`, `relations` and `read` on its topic. A known path goes straight to `read` only to open that source; it does not replace searching for the decisions on the topic or following that source's relations. A read-only helper can do the searching and following for an agent and return the passages verbatim with document, lines and version, never a summary; that quote orients the agent, which reads with `read`, on the exact range, each rule it applies, cites or shows the owner. A [locating search](#locate-without-copying) orients in the same way. Where the [recovery hook](#enforce-recovery-with-host-hooks) is registered, it denies the helper's launch until the agent has run a retrieval itself, so the agent starts with a focused `search`. Apply settled decisions autonomously; expand with available documentation and tools, then ask the owner only if they cannot resolve a consequential question.

### Search source passages

`search <query>` uses deterministic SQLite FTS5/BM25 in memory over the original nonoverlapping 32-line lexical windows. It tokenizes Unicode terms after the same lowercase/NFKC normalization of the sources and the query, so `3ª` also matches `3a`, `m²` matches `m2` and a ligature copied from a PDF matches its letters, and searches with OR semantics. Symbols separate words, also those NFKC writes with letters: `HiveX™` matches `HiveX` and `40㎡` matches both `40` and `m²`. Keeping those ranking units avoids penalizing useful terms merely because their section is longer. Titles are not copied into every window. Ranking is lexical relevance, not semantic approval.

For each match, the shared Markdown parser identifies the sections touched by its window, including child subsections through the next same-or-higher heading. The smallest contiguous range covering those sections and the original match is returned when it fits 8192 UTF-8 bytes. It may include several adjacent sections. Larger context retains the original complete lexical window with coordinates for further reading. Expansion never narrows away text from the ranked match. Identical expanded ranges are returned once with their best original score; distinct larger-window loci remain available. Returned context ranges can still overlap, so reuse already read text. Fenced code and quoted/list headings do not create section boundaries. No related document or whole corpus is expanded automatically.

Before applying a match, read its complete relevant section and governing document context, or the whole authority when their boundaries are unclear. Follow relevant dependencies, incoming exceptions and replacements, and compare the proposed behavior with those rules as the [`hivex` skill](../skills/hivex/SKILL.md#recover-sources-before-deciding) says. Reuse already inspected current passages; context expansion does not recover every document-wide condition or certify comprehension.

Each `matches` entry retains `document`, `version`, `historical`, `lineStart`, `lineEnd` and exact `text`, reproducible with `read`. Its `context` adds `lineStart`, `lineEnd` and `complete` for the structural range. False means read that range when needed; true confirms only that its source text is present, not that all applicable rules are known. A passage copies no heading label. Ordinary searches exclude archives. Use `--historical` to include selected history or repeated `--source <document>` to restrict the search to specified selected documents, including archives. Invalid or excluded explicit sources are errors.

`--limit` defaults to 6, maximum 64. `--max-bytes` defaults to 16384, maximum 65536, and bounds the complete serialized UTF-8 JSON. Passages are never cut to fit. Follow `continuation` with `--cursor` and identical sources/options; changed versions or options return `INVALID_CURSOR`. Cursors from the prior unexpanded search contract are also invalid. If the next complete passage cannot fit, `OUTPUT_LIMIT` cites its document/range for focused `read`. Indexing more than 32768 nonblank passages returns `SEARCH_LIMIT`; narrow source selection instead of accepting silent omissions. Source-discovery warnings mark `status` and `coverage` as `partial`. The shared parser also bounds each document to 32768 heading/explicit-anchor records; excess returns `ANCHOR_LIMIT` for narrower source selection. A complete empty lexical result proves only absence of matching terms within the declared scope.

The shared metadata convention requires topic `tags` in documentation under `docs/`. Their frontmatter text is already searchable, so `search "data-retention"` can find that keyword even when it occurs only in tags. Tags neither select authority nor imply a relationship; this is ordinary lexical search, without a tag-only filter or a separate index.

#### Locate without copying

`--locate` returns where each match is instead of its text, so an agent can choose what to read. It is an option: it can save context when the agent applies few of the matches, and the total depends on the reads and navigation those need, while the plain search already carries the text of the matches it returns. Ranking, deduplication, coordinates, `--limit`, `--max-bytes`, `OUTPUT_LIMIT` and continuation are those of passages, and the option is part of the cursor: a continuation from one mode is `INVALID_CURSOR` in the other. Each location keeps `document`, `version`, `historical`, `lineStart` and `lineEnd`, and `context` with its `lineStart` and `lineEnd` but no `complete`, because no text is present; there is no `text`:

- `headings` lists the texts of the headings enclosing the excerpt's first line, outermost first. `section` gives the `lineStart` and `lineEnd` of the innermost one's section through its subsections, or of the preamble before the first heading.
- `excerpt` gives `lineStart`, `lineEnd` and exact `text`, as `read` returns them, of up to three whole lines of the match. It starts at the match's first nonblank line with the most distinct query terms, which is returned whole even when it is longer than 512 bytes; the next lines are added only while the excerpt stays within 512 bytes, and trailing blank lines are left out.
- `relations` lists, in literal order, the `outgoing` kinds the matched document declares and the `incoming` kinds that ordinary sources, or the document itself, declare towards the whole document or a range overlapping `section`. They are resolved as [`relations`](#navigate-authored-relationships) resolves them, with its limits, so a malformed or duplicate declaration returns its `INVALID_RELATION`. A declaration whose target or anchor does not resolve is left out and counted in the warnings as `relations` counts it, in the room the locations leave, with partial coverage, whichever document declares it (owner, 2026-12-01, [#279](https://github.com/H1V35/hivex/issues/279)).

A location only orients. Empty `relations` do not make a section unqualified: an exception in prose or an undeclared dependency is only in the text. Before applying, citing or showing the owner a rule, read its whole `section` with `read`, and its `context` or the governing document when the section's boundaries leave the rule unclear; follow its `relations` and check its exceptions and replacements.

### Navigate authored relationships

`relations <document>` uses an exact selected document ID, without a source fragment. `--direction outgoing|incoming|both` defaults to `both`. Incoming navigation scans ordinary sources and the queried document; other archived declarations are excluded. Historical destinations remain reachable, and explicitly querying an archived document reads its own declarations.

Results preserve `kind`, exact `literal`, authored `from`/`to` and `reason`. `navigation` is `outgoing`, `incoming` or `self`. References carry source versions, historical flags, optional destination anchors and one-based ranges. Version 0.11.0 gives an explicit anchor on the line right after a heading the nearest following heading's section, as the relationship contract specifies; earlier versions ended it with the preceding heading's section. Read the destination range, then query the next document to follow relevant indirect dependencies. No recursion or relationship inference runs automatically.

The [authored relationship contract v1](../skills/hivex/references/markdown.md#make-relationships-explicit) owns the five literals and exact `## Relationships` grammar. Invalid declarations and duplicate entries are located errors, whether or not their target resolves. A declaration whose target is not a selected source (missing, excluded or out of the project), or whose anchor is missing or ambiguous, is left unresolved. In the queried document it is a located error. In another source the query continues without it, with `status` and `coverage` `partial`: `warnings` gains one entry for that document, whose `path` is the document and whose `message` counts its unresolved declarations and gives the first one's line and cause. `check --source <document>` reports each as a located finding (owner, 2026-12-01, [#279](https://github.com/H1V35/hivex/issues/279)). These entries take only the room a page's results leave within `--max-bytes`. The page keeps room for one more entry, whose `path` is `.`, that counts the declarations and documents without their own entry and points to `check`, with `--historical` for archived sources; the documents' entries fill the rest in order, and from the first that does not fit, that entry counts the rest. A page's first result never gives way to them: beside a lone result that leaves no room even for that entry, the page has no entry for these declarations, and `status` and `coverage` remain `partial`. So however many declarations and documents a move breaks and however long their paths are, these warnings never cause `OUTPUT_LIMIT`. An ID repeated in a document leaves unresolved only the links to that ID. Ordinary prose links outside the block remain useful navigation.

`--limit` defaults to 20, maximum 2048. `--max-bytes` defaults to 16384, maximum 65536, including complete JSON metadata. A cursor binds versions and query options. Entries are never cut; a nonfitting entry returns `OUTPUT_LIMIT`. Source warnings produce partial coverage. A query validates at most 2048 declarations across its scanned sources; excess returns `RELATION_LIMIT`, not a truncated success. Narrow source selection or query outgoing relations of one document when that bound is reached.

### Read exact sources

`sources` lists source metadata with `--limit`, `--max-bytes` and snapshot-bound `--cursor`. `read <document> --from <line> --to <line>` returns exact source text and version. Read's `--max-bytes` bounds the text payload on complete line boundaries; metadata remains additional. Inspect `truncated` and `continuation`, and continue when needed: with `reason` `max-bytes` the requested range was cut, and `from` and `to` are what remains of it; with `range` it is complete, and they are the rest of the source. Reading an archived document explicitly preserves its historical flag.

`--if-changed <version>` passes the version the caller already holds, such as one received in a handoff or read before a review delta. When the source still has that version, `read` validates the range and returns `unchanged: true` with the source's `id`, `hash` and current `historical` flag, the requested `lineStart` and `lineEnd`, and no `text`; otherwise it reads as usual, with `unchanged: false`. HiveX keeps no record of what was read: the caller holds the version. A value that is not a 64-character lowercase hexadecimal version is `INVALID_ARGUMENT`.

## Validate structure

`check` validates outer metadata for all selected Markdown under any `docs/` directory, including nested docs, templates and archived wrappers. It validates body references and formal relationships in ordinary selected sources, including Markdown outside `docs/`. Repeated `--source <document>` restricts the checked authorities/callers and includes a historical body when selected; `--historical` includes all selected historical bodies explicitly. The default checks archived wrapper metadata without reopening frozen body conventions. Historical targets can be validated without adding their declarations to the ordinary backlog. Checks reuse the relationship parser and target/anchor resolver, plus source-coordinate Markdown links; external (including protocol-relative) and non-Markdown links remain outside this scope. Ordinary local links may contain a query, which is ignored when resolving their path/fragment; formal relationship targets retain their stricter query-free grammar. Missing or excluded Markdown targets, escapes and missing/ambiguous anchors are findings. An anchor ID that a document gives to more than one section is also a finding in that document, on the line of each later occurrence (owner, 2026-12-01, [#279](https://github.com/H1V35/hivex/issues/279)). Reserved `## Relationships` blocks must follow the shared grammar; rename a domain section with that heading while preserving its old anchor. A [pending-implementation mark](../skills/hivex/assets/project/docs/adr/README.md#mark-a-rule-pending-implementation) in prose that ` in ` and a link do not follow is an `INVALID_PENDING_MARK` finding on its line; code and fenced blocks are not prose.

Metadata uses the [shared convention](../skills/hivex/references/markdown.md#document-dates): the eight allowed fields, their order, required fields, YAML types, exact states, real calendar dates and nonempty distinct lowercase kebab-case tags. Only the outer header is parsed; inner historical metadata stays original. Outer YAML is limited to 65536 bytes. `INVALID_METADATA` findings identify the source version, line, column and field when known. The checker validates `source` as nonempty text; it does not fetch that reference or certify its provenance. Dates are checked as calendar dates, without inferring Git history or changes. Legacy sources remain readable through `search` and `read` while their headers are migrated. A Relationships block is never required.

A report contains `checkedDocuments` (the union), `checkedMetadataDocuments`, `checkedReferenceDocuments`, `totalFindings`, source versions, located findings, warnings and explicit coverage. Version 0.9.0 introduces metadata validation and these separate counters. Check continuations use version 2; restart a check rather than resuming a version 1 cursor. `ready` means no findings in its structural scope; `failed` exits with code 1 and JSON on stdout; argument/configuration errors use stderr. Source omissions produce `partial` rather than a certificate of completeness. The checker does not infer relationships, semantic authority, contradiction, implementation or permission.

`--limit` defaults to 20, maximum 2048; `--max-bytes` defaults to 16384, maximum 65536, including the whole serialized JSON. Follow `continuation` with the same options and snapshot; a stale cursor fails. Findings are never cut to fit. A query supports at most 32768 local Markdown references and 2048 findings; excess returns `CHECK_LIMIT` for narrowed validation. Each document supports at most 32768 heading/explicit anchor records; excess returns `ANCHOR_LIMIT` without claiming valid navigation. Query-local reuse retains at most 65536 target anchors across documents; excess also returns `ANCHOR_LIMIT` for narrower source selection.

## Maintain project knowledge

Before writing, inspect the map and search existing current and relevant historical authorities. Update the existing home for the topic/scope. Keep acceptance, implementation, verification and permission distinct under the [state catalogue](../skills/hivex/assets/project/docs/adr/README.md#decision-and-delivery-states). Maintain affected Markdown, authored relationships and callers alongside code changes. Validate affected sources with `check --source`, inspect omissions and continuations, and check supported behavior before integration; independent review judges semantic correctness against a defined source/code revision.

## Migrate from npm

Versions up to 0.11.1 were distributed as the npm package `@h1v35/hivex`, deprecated after that release, and `init` linked `.agents/skills/<name>` into `node_modules`. To move a project to a release:

1. [Install the CLI](#install-the-cli) from a release archive or with Cargo.
2. Run `hivex update` in the project. It replaces each skill link into `node_modules`, and Claude's skill links, with copies and pins the installed version in `hivex.json`.
3. Remove the dependency with `npm uninstall @h1v35/hivex` (`bun remove @h1v35/hivex` in Bun projects).

Replace `npx hivex` and `bun hivex` in scripts and project instructions with `hivex`, then commit the copied skills, `hivex.json` and the dependency change.

<a id="update-and-repair-knowledge"></a>
## Migrate from the inferred graph runtime

Version 0.8.0 retires `update`, `ask`, `neighbors`, model-assisted `review`, `warnings`, `snapshot`, `recover`, `prune` and graph `status`. They return `COMMAND_RETIRED`, without opening or changing legacy data. Since 2026-10-19 the `update` name is reused for [project updates](#update-a-project), which never open graph data; the other names stay retired. `search` now returns source passages rather than extracted decisions. Model/profile/budget options are no longer accepted by source commands. Use the responsible agent and workflow skills for interpretation and review.

Before removing a project's old shared graph from ordinary tracking, preserve its useful decisions in Markdown and retain needed execution evidence. Keep original SQLite, snapshots, failed candidates, receipts, unknown consumption and consumed budgets unchanged; do not relabel pending work as completed. The [0.7.8 command record](archive/runtime/graph-cli-0.7.8.md) and [domain contract](archive/runtime/domain-contract-0.7.8.md) describe historical behavior. Use a preserved pinned legacy package only for a concrete historical investigation; the current CLI does not resume those operations or silently replay them.

The former #152 check-context optimization is superseded by runtime retirement, not completed graph maintenance. Its checkpoint and evidence remain preserved. Source-only operations create no persistent index or query artifacts. SQLite remains solely an ephemeral FTS implementation; existing execution databases remain historical files.

## Development

Use the Rust release pinned in `rust-toolchain.toml` and Git 2.45 or newer; HiveX declares no minimum Rust version. The [engineering guideline](guidelines/engineering.md) and [Rust quality standard](guidelines/rust-quality.md) own review, checks and module boundaries.

```sh
cargo fmt --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked --release --bin hivex
HIVEX_TEST_BINARY=target/release/hivex cargo test --locked
```

`HIVEX_TEST_BINARY` runs the public CLI contracts against the given executable (`target/release/hivex.exe` on Windows). Contract deadlines assume an optimized build, as users install it. The Quality workflow runs these steps on `macos-15`, `ubuntu-latest` and `windows-latest`; a final `quality` job, which the `main` ruleset requires, passes only when every platform passed. Contract tests that create symbolic links run only on Unix. No synthetic model server or model test suite remains.

HiveX [adopts itself](guidelines/engineering.md#shared-project-foundation): after changing a bundled skill or template, or the version, run `target/release/hivex update` and commit what it changes. On Linux, Quality also runs that executable's `update` and `init` and fails while they would change the repository.

The development tool has one command, `cargo run --locked --bin hivex-dev -- notices <target> <output>`, which writes the third-party license notices for a target's normal and build dependencies, excluding development-only analyzers. The release workflow ships them in each archive; follow the [release procedure](procedures/releasing.md) to publish a release.

## Relationships

- Implements [Reliable Markdown workflow](adr/0014-reliable-markdown-and-explicit-relationships.md#decision): focused reading and authored navigation apply the source-first policy.
