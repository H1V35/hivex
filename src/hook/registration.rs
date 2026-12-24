//! Whether each host the project has a directory for registers `hivex hook`, and the configuration
//! that registers it when it does not. It only reads the host's project settings: HiveX never
//! writes them.

use super::shell;
use regex::Regex;
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

/// One host's project settings and the hooks that apply the recovery rule there.
struct Host {
  name: &'static str,
  directory: &'static str,
  /// JSON settings files that can register the hook; the first is the one to edit.
  files: &'static [&'static str],
  /// Other settings files the host reads, which HiveX does not parse.
  unread: &'static [&'static str],
  /// For each event, the matcher values its hook must cover, each as its aliases.
  events: &'static [(&'static str, &'static [&'static [&'static str]])],
  /// The tools `PreToolUse` must see: edits, agent launches and shell commands.
  gated: &'static str,
  shell: &'static str,
  /// How the host treats a failed `PreToolUse` hook, when it lets that be configured: the call
  /// must go ahead.
  on_failure: Option<&'static str>,
  /// The setting that turns off every hook, when the host has one in `files`.
  off: Option<&'static str>,
  steps: &'static str,
  /// What to do when an unparsed settings file names the hook.
  unverified_steps: &'static str,
  /// How the project gates its MCP servers' writing tools, in every state of the report.
  mcp: &'static str,
  /// Whether a matcher of plain names is a list compared exactly, as Claude Code's is, rather than
  /// a regular expression, as Codex's always is.
  lists: bool,
  documentation: &'static str,
  note: Option<&'static str>,
}

const STARTS: &[&[&str]] = &[&["startup"], &["resume"], &["clear"], &["compact"]];
const COMPACTIONS: &[&[&str]] = &[&["manual"], &["auto"]];

const HOSTS: &[Host] = &[
  Host {
    name: "claude",
    directory: ".claude",
    files: &[".claude/settings.json", ".claude/settings.local.json"],
    unread: &[],
    events: &[
      ("SessionStart", STARTS),
      ("SubagentStart", &[]),
      (
        "PreToolUse",
        &[
          &["Edit"],
          &["Write"],
          &["NotebookEdit"],
          &["Agent"],
          &["Workflow"],
          &["Bash"],
          &["PowerShell"],
        ],
      ),
      ("PostToolUse", &[&["Bash"], &["PowerShell"]]),
      ("PostCompact", COMPACTIONS),
      ("SessionEnd", &[]),
    ],
    gated: "Edit|Write|NotebookEdit|Agent|Workflow|Bash|PowerShell",
    shell: "Bash|PowerShell",
    // Without Git Bash, Claude Code otherwise blocks the call when this hook fails.
    on_failure: Some("continue"),
    off: Some("disableAllHooks"),
    steps: "Install a HiveX release that has the hook command on PATH first, and use Claude Code 2.1.295 or later, which reads onFailure. Then merge configuration into .claude/settings.json, keeping its other settings and hooks. Claude Code runs project hooks once the workspace is trusted.",
    unverified_steps: "",
    mcp: "The PreToolUse matcher gates Claude Code's own editing tools. Add to it the tools of the project's MCP servers that write or change state, by the names Claude Code reports: mcp__<server>__<tool>, or mcp__plugin_<plugin>_<server>__<tool> for a plugin's server. Leave read-only ones out.",
    lists: true,
    documentation: "https://code.claude.com/docs/en/hooks",
    note: None,
  },
  Host {
    name: "codex",
    directory: ".codex",
    files: &[".codex/hooks.json"],
    unread: &[".codex/config.toml"],
    events: &[
      ("SessionStart", STARTS),
      ("SubagentStart", &[]),
      (
        "PreToolUse",
        &[
          &["Bash"],
          &["apply_patch", "Edit", "Write"],
          &["spawn_agent", "Agent"],
        ],
      ),
      ("PostToolUse", &[&["Bash"]]),
      ("PostCompact", COMPACTIONS),
      ("SessionEnd", &[]),
    ],
    gated: "^(Bash|apply_patch|spawn_agent)$",
    shell: "^Bash$",
    on_failure: None,
    off: None,
    steps: "Install a HiveX release that has the hook command on PATH first. Then merge configuration into .codex/hooks.json and review and trust the new hooks in /hooks; Codex skips hooks it has not trusted. HiveX does not parse config.toml.",
    unverified_steps: "HiveX does not parse config.toml, which names hivex hook. Check that its registration covers every event and matcher in configuration and complete it there, rather than adding a second registration to .codex/hooks.json that Codex would run as well.",
    mcp: "The PreToolUse matcher gates Codex's own editing tools. Add to it the tools of the project's MCP servers that write or change state, by the names Codex reports, mcp__<server>__<tool>. Leave read-only ones out.",
    lists: false,
    documentation: "https://learn.chatgpt.com/docs/hooks",
    note: Some(
      "Verified against Codex's documentation only, not in a Codex session. Codex documents no agent id for tool events, so a subagent shares its parent session's recovery.",
    ),
  },
];

/// For each host whose directory the project at `root` has, `registered` when its settings run
/// `hivex hook` on every event and matcher value of the kit, or `recommended` with the missing
/// events, the configuration to merge and the steps, also when the file in `disabledBy` turns off
/// every hook; `unverified` instead when a settings file HiveX does not parse names the hook.
pub fn registrations(root: &Path) -> Value {
  HOSTS
    .iter()
    .filter(|host| root.join(host.directory).is_dir())
    .map(|host| {
      let settings: Vec<(&str, Value)> = host
        .files
        .iter()
        .filter_map(|file| {
          let bytes = fs::read(root.join(file)).ok()?;
          Some((*file, serde_json::from_slice(&bytes).ok()?))
        })
        .collect();
      let disabled = disabled_by(&settings, host);
      let missing: Vec<&str> = host
        .events
        .iter()
        .filter(|(event, values)| !registered(&settings, event, values, host))
        .map(|(event, _)| *event)
        .collect();
      let mut report =
        json!({"documentation": host.documentation, "host": host.name, "mcp": host.mcp});
      if let Some(note) = host.note {
        report["note"] = json!(note);
      }
      if missing.is_empty() && disabled.is_none() {
        report["status"] = json!("registered");
        return report;
      }
      let unread: Vec<&str> = host
        .unread
        .iter()
        .copied()
        .filter(|file| {
          fs::read_to_string(root.join(file)).is_ok_and(|text| text.contains("hivex hook"))
        })
        .collect();
      report["configuration"] = configuration(host);
      report["file"] = json!(host.files[0]);
      report["missing"] = json!(missing);
      report["status"] = json!(if unread.is_empty() {
        "recommended"
      } else {
        "unverified"
      });
      report["steps"] = json!(host.steps);
      if !unread.is_empty() {
        report["steps"] = json!(host.unverified_steps);
        report["unread"] = json!(unread);
      }
      if let (Some(file), Some(off)) = (disabled, host.off) {
        let enable = format!("Remove {off} from {file}, because it turns off every hook.");
        report["disabledBy"] = json!(file);
        report["steps"] = json!(if missing.is_empty() {
          enable
        } else {
          format!("{enable} {}", host.steps)
        });
      }
      report
    })
    .map(|mut report| {
      report.as_object_mut().map(serde_json::Map::sort_keys);
      report
    })
    .collect()
}

/// The file whose setting turns off every hook of `host`. The host reads the last of `files` that
/// has the setting, so a `false` there keeps the hooks on.
fn disabled_by<'a>(settings: &[(&'a str, Value)], host: &Host) -> Option<&'a str> {
  let off = host.off?;
  settings
    .iter()
    .rev()
    .find_map(|(file, settings)| Some((*file, settings.get(off)?.as_bool()?)))
    .filter(|(_, disabled)| *disabled)
    .map(|(file, _)| file)
}

fn configuration(host: &Host) -> Value {
  let handler = json!([{"type": "command", "command": "hivex hook", "timeout": 10}]);
  let all = json!([{"hooks": handler}]);
  let mut gate = handler[0].clone();
  if let Some(on_failure) = host.on_failure {
    gate["onFailure"] = json!(on_failure);
  }
  json!({"hooks": {
    "SessionStart": all,
    "SubagentStart": all,
    "PreToolUse": [{"matcher": host.gated, "hooks": [gate]}],
    "PostToolUse": [{"matcher": host.shell, "hooks": handler}],
    "PostCompact": all,
    // Both hosts give `SessionEnd` a short budget, so it keeps the host's default timeout.
    "SessionEnd": [{"hooks": [{"type": "command", "command": "hivex hook"}]}],
  }})
}

/// Whether the matcher groups of `event` that run the hook cover every value in `values`. A handler
/// counts when it runs unconditionally and lets the call go ahead if it fails, with the host's
/// failure setting when the kit's gate needs one.
fn registered(settings: &[(&str, Value)], event: &str, values: &[&[&str]], host: &Host) -> bool {
  let failure = host.on_failure.filter(|_| event == "PreToolUse");
  let groups: Vec<&Value> = settings
    .iter()
    .flat_map(|(_, file)| file["hooks"][event].as_array().into_iter().flatten())
    .filter(|group| {
      group["hooks"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|handler| {
          // A background hook cannot deny the call, and an `if` condition narrows it.
          handler["type"] == "command"
            && runs_hook(handler)
            && handler["async"] != true
            && handler["asyncRewake"] != true
            && handler.get("if").is_none()
            && handler["onFailure"] != "block"
            && failure.is_none_or(|failure| handler["onFailure"] == failure)
        })
    })
    .collect();
  !groups.is_empty()
    && values.iter().all(|aliases| {
      groups.iter().any(|group| {
        aliases
          .iter()
          .any(|value| covers(group["matcher"].as_str(), value, host.lists))
      })
    })
}

/// Both hosts match every value with an omitted, empty or `*` matcher and test any other matcher
/// as a regular expression, except that Claude Code (`lists`) compares a matcher of only letters,
/// digits, `_`, `-`, spaces, `,` and `|` as a list of exact names separated by `|` or `,`.
fn covers(matcher: Option<&str>, value: &str, lists: bool) -> bool {
  let plain = |c: char| c.is_ascii_alphanumeric() || "_- ,|".contains(c);
  match matcher.unwrap_or_default() {
    "" | "*" => true,
    names if lists && names.chars().all(plain) => {
      names.split(['|', ',']).any(|name| name.trim() == value)
    }
    pattern => Regex::new(pattern).is_ok_and(|pattern| pattern.is_match(value)),
  }
}

/// A handler that runs `hivex hook`, also through a path to the executable, in Claude Code's exec
/// form (`command` with `args`) or in shell form, read by the handler's `shell`. Without one, Claude
/// Code uses Bash, and on Windows PowerShell when Git Bash is missing, so there both must run it.
fn runs_hook(handler: &Value) -> bool {
  let command = handler["command"].as_str().unwrap_or_default();
  if let Some(arguments) = handler.get("args") {
    return *arguments == json!(["hook"]) && shell::program(command) == "hivex";
  }
  let bash = shell::runs_hook(command, true);
  let powershell = shell::runs_hook(command, false);
  match handler.get("shell").map(Value::as_str) {
    None => bash && (powershell || !cfg!(windows)),
    Some(Some("bash")) => bash,
    Some(Some("powershell")) => powershell,
    Some(_) => false,
  }
}
