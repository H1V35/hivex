use crate::compatibility::{civil_date, normalize_path, project_directory};
use crate::error::{HiveXError, Result};
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag};
use serde_json::{Value, json, value::RawValue};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

// The managed rule stays last so earlier project rules cannot re-include its path.
const IGNORE_RULE: &str = "/.hivex/";
/// Where agents read the skills: Claude Code only from `.claude/skills`, other agents from
/// `.agents/skills`. Each gets a committed copy, because Git cannot share links with Windows and
/// ignored links leave every new clone and worktree without skills (#244).
const SKILL_DIRECTORIES: [&str; 2] = [".agents/skills", ".claude/skills"];
/// This release; `hivex.json` pins the release a project expects.
const VERSION: &str = env!("CARGO_PKG_VERSION");
const CONFIG: &str = "hivex.json";
const IGNORE_FILE: &str = ".gitignore";
/// The skill files HiveX installed, so `update` can remove what a release drops.
const MANAGED: &str = ".agents/.hivex-managed.json";
const AGENTS: &str = "AGENTS.md";
/// The bundled entrypoint, whose marked section on which skill each kind of work loads every
/// project's `AGENTS.md` keeps current (#230).
const AGENTS_TEMPLATE: &str = include_str!("../../skills/hivex/assets/project/AGENTS.md");
const SKILLS_START: &str = "<!-- hivex:skills -->";
const SKILLS_END: &str = "<!-- /hivex:skills -->";
/// The rule that ignored Claude's former per-machine links, which would now keep the committed
/// copies out of Git.
const FORMER_LINK_RULE: &str = "/.claude/skills/hivex*";

/// Bundled files under `prefix`, by their path relative to it.
macro_rules! bundled {
  ($prefix:literal: $($path:literal),* $(,)?) => {
    &[$(($path, include_bytes!(concat!($prefix, $path)))),*]
  };
}

/// Project foundation files: created when missing and never changed afterwards, but for the
/// skills section of `AGENTS.md`.
static TEMPLATE_FILES: &[(&str, &[u8])] = bundled![
  "../../skills/hivex/assets/project/":
  "AGENTS.md",
  "docs/CONTEXT.md",
  "docs/PRD.md",
  "docs/README.md",
  "docs/adr/README.md",
  "docs/guidelines/engineering.md",
  "docs/guidelines/triage-labels.md",
  "docs/procedures/independent-review.md",
  "docs/procedures/issue-tracker.md",
  "docs/procedures/self-hosted-runners.md",
  "hivex.json",
];

/// The complete skills, relative to `.agents/skills/`: `init` creates missing files and `update`
/// makes them identical to this release.
static SKILL_FILES: &[(&str, &[u8])] = bundled![
  "../../skills/":
  "hivex-design/SKILL.md",
  "hivex-design/references/visual-review.md",
  "hivex-document/SKILL.md",
  "hivex-git/SKILL.md",
  "hivex-git/assets/labels.json",
  "hivex-implement/SKILL.md",
  "hivex-review/SKILL.md",
  "hivex/SKILL.md",
  "hivex/assets/project/AGENTS.md",
  "hivex/assets/project/docs/CONTEXT.md",
  "hivex/assets/project/docs/PRD.md",
  "hivex/assets/project/docs/README.md",
  "hivex/assets/project/docs/adr/README.md",
  "hivex/assets/project/docs/guidelines/engineering.md",
  "hivex/assets/project/docs/guidelines/triage-labels.md",
  "hivex/assets/project/docs/procedures/independent-review.md",
  "hivex/assets/project/docs/procedures/issue-tracker.md",
  "hivex/assets/project/docs/procedures/self-hosted-runners.md",
  "hivex/assets/project/hivex.json",
  "hivex/references/markdown.md",
  "hivex/templates/README.md",
  "hivex/templates/python/docs/guidelines/python.md",
  "hivex/templates/rust/docs/guidelines/rust.md",
  "hivex/templates/swift/docs/guidelines/ios.md",
  "hivex/templates/swift/docs/guidelines/swift.md",
  "hivex/templates/typescript/docs/guidelines/typescript.md",
];

/// The skill a path relative to `.agents/skills/` belongs to.
fn skill_name(path: &str) -> &str {
  path.split('/').next().unwrap_or(path)
}

/// A host CLI and the idempotent steps it runs for the ponytail plugin.
type HostSteps = (&'static str, &'static [&'static [&'static str]]);

/// `init` installs ponytail only where `plugin list --json` does not show it.
const PONYTAIL_INSTALL: [HostSteps; 2] = [
  (
    "claude",
    &[
      &["plugin", "marketplace", "add", "DietrichGebert/ponytail"],
      &["plugin", "install", "ponytail@ponytail"],
    ],
  ),
  (
    "codex",
    &[
      &["plugin", "marketplace", "add", "DietrichGebert/ponytail"],
      &["plugin", "add", "ponytail@ponytail"],
    ],
  ),
];

/// `update` also refreshes the marketplace and brings ponytail to its latest release.
const PONYTAIL_UPDATE: [HostSteps; 2] = [
  (
    "claude",
    &[
      &["plugin", "marketplace", "add", "DietrichGebert/ponytail"],
      &["plugin", "marketplace", "update", "ponytail"],
      &["plugin", "install", "ponytail@ponytail"],
      &["plugin", "update", "ponytail@ponytail"],
    ],
  ),
  (
    "codex",
    &[
      &["plugin", "marketplace", "add", "DietrichGebert/ponytail"],
      &["plugin", "marketplace", "upgrade", "ponytail"],
      &["plugin", "add", "ponytail@ponytail"],
    ],
  ),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum OperationState {
  Created,
  Preserved,
  Updated,
  Removed,
}

impl OperationState {
  const fn planned(exists: bool) -> Self {
    if exists {
      Self::Preserved
    } else {
      Self::Created
    }
  }
}

struct FileOperation {
  absolute_path: PathBuf,
  content: Content,
  path: String,
  state: OperationState,
}

enum Content {
  Bytes(Vec<u8>),
  /// A former link to a skill: npm's in `.agents/skills` or Claude's in `.claude/skills`,
  /// replaced by a copy or removed with its retired skill.
  Unlink,
  /// A managed file that the installed release no longer provides.
  Remove,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DestinationKind {
  File,
  Link,
}

struct Destination {
  absolute_path: PathBuf,
  exists: bool,
}

fn error(code: &str, message: impl Into<String>) -> HiveXError {
  HiveXError::new(code, message)
}

fn project_root(requested: &str) -> Result<PathBuf> {
  let directory = project_directory(requested).map_err(|mut root_error| {
    // init has always reported the reason in its message, without details.
    let details = root_error.details.take();
    if let Some(reason) = details
      .as_ref()
      .and_then(|details| details["reason"].as_str())
    {
      root_error.message = format!("{}: {reason}", root_error.message);
    }
    root_error
  })?;
  fs::canonicalize(directory)
    .map(without_verbatim_prefix)
    .map_err(|read_error| error("INVALID_ROOT", read_error.to_string()))
}

/// `canonicalize` returns `\\?\` paths on Windows, which Git for Windows cannot use; the
/// standard library adds the prefix back where long paths need it.
fn without_verbatim_prefix(path: PathBuf) -> PathBuf {
  #[cfg(windows)]
  if let Some(rest) = path.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
    if let Some(share) = rest.strip_prefix(r"UNC\") {
      return PathBuf::from(format!(r"\\{share}"));
    }
    if rest.as_bytes().get(1) == Some(&b':') {
      return PathBuf::from(rest);
    }
  }
  path
}

fn destination(root: &Path, relative_path: &str, kind: DestinationKind) -> Result<Destination> {
  let absolute_path = normalize_path(&root.join(relative_path));
  let relative = absolute_path.strip_prefix(root).map_err(|_| {
    error(
      "INVALID_DESTINATION",
      format!("Initialization path escapes the project root: {relative_path}"),
    )
  })?;
  if relative.as_os_str().is_empty() {
    return Err(error(
      "INVALID_DESTINATION",
      format!("Initialization path escapes the project root: {relative_path}"),
    ));
  }

  let components: Vec<_> = relative.components().collect();
  let mut current = root.to_path_buf();
  for (index, component) in components.iter().enumerate() {
    let Component::Normal(part) = component else {
      return Err(error(
        "INVALID_DESTINATION",
        "Initialization paths must be relative project files",
      ));
    };
    current.push(part);
    let metadata = match fs::symlink_metadata(&current) {
      Ok(metadata) => metadata,
      Err(read_error) if read_error.kind() == std::io::ErrorKind::NotFound => {
        return Ok(Destination {
          absolute_path,
          exists: false,
        });
      }
      Err(read_error) => {
        return Err(error(
          "INVALID_DESTINATION",
          format!("Unable to inspect initialization path {relative_path}: {read_error}"),
        ));
      }
    };
    validate_destination_component(
      &metadata,
      relative_path,
      index == components.len() - 1,
      kind,
    )?;
  }
  Ok(Destination {
    absolute_path,
    exists: true,
  })
}

fn split_crlf_lines(text: &str) -> impl Iterator<Item = &str> {
  text
    .split('\n')
    .map(|line| line.strip_suffix('\r').unwrap_or(line))
}

fn lacks_ignore_rule(text: &str) -> bool {
  // The last matching rule wins, so a later negation could re-include local state.
  split_crlf_lines(text)
    .filter(|line| *line == IGNORE_RULE || line.starts_with('!'))
    .last()
    != Some(IGNORE_RULE)
}

/// `existing` with the `retired` rules removed and the managed rule appended when missing, or
/// `None` when nothing changes.
fn ignore_update(existing: Option<&[u8]>, retired: &[&str]) -> Option<Vec<u8>> {
  let existing = existing.unwrap_or_default();
  let mut bytes: Vec<u8> = existing
    .split_inclusive(|byte| *byte == b'\n')
    .filter(|line| {
      let line = line.strip_suffix(b"\n").unwrap_or(line);
      let line = line.strip_suffix(b"\r").unwrap_or(line);
      !retired.iter().any(|rule| rule.as_bytes() == line)
    })
    .flatten()
    .copied()
    .collect();
  let text = String::from_utf8_lossy(&bytes).into_owned();
  let missing = lacks_ignore_rule(&text);
  if !missing && bytes == existing {
    return None;
  }
  let newline = if existing.windows(2).any(|pair| pair == b"\r\n") {
    "\r\n"
  } else {
    "\n"
  };
  if !text.is_empty() && !text.ends_with('\n') {
    bytes.extend_from_slice(newline.as_bytes());
  }
  if missing {
    bytes.extend_from_slice(IGNORE_RULE.as_bytes());
    bytes.extend_from_slice(newline.as_bytes());
  }
  Some(bytes)
}

fn template_operations(root: &Path) -> Result<Vec<FileOperation>> {
  let created_at = creation_date()?;
  TEMPLATE_FILES
    .iter()
    .map(|(path, bytes)| {
      let target = destination(root, path, DestinationKind::File)?;
      let bytes = match *path {
        _ if target.exists => bytes.to_vec(),
        CONFIG => pinned_config(bytes)?,
        _ if is_dated(path) => dated_template(bytes, &created_at),
        _ => bytes.to_vec(),
      };
      Ok(FileOperation {
        absolute_path: target.absolute_path,
        content: Content::Bytes(bytes),
        path: (*path).to_owned(),
        state: OperationState::planned(target.exists),
      })
    })
    .collect()
}

/// The configuration object, accepting the optional UTF-8 BOM that source selection accepts.
fn config_object(bytes: &[u8]) -> Result<serde_json::Map<String, Value>> {
  let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
  match serde_json::from_slice(bytes) {
    // Extensions were removed in 0.18.0; `update` would otherwise retire the skills they installed.
    Ok(Value::Object(object)) if object.contains_key("extensions") => Err(error(
      "INVALID_CONFIG",
      format!("{CONFIG} has unsupported field: extensions"),
    )),
    Ok(Value::Object(object)) => Ok(object),
    _ => Err(error(
      "INVALID_CONFIG",
      format!("{CONFIG} must contain a JSON object"),
    )),
  }
}

/// `config` with only its `version` value set to this release, or the field added first when missing.
fn pinned_config(config: &[u8]) -> Result<Vec<u8>> {
  config_object(config)?;
  let start = config.iter().position(|byte| *byte == b'{').unwrap_or(0);
  let raw: BTreeMap<String, &RawValue> = serde_json::from_slice(&config[start..])?;
  if let Some(version) = raw.get("version").map(|value| value.get()) {
    let (head, tail) = config.split_at(version.as_ptr().addr() - config.as_ptr().addr());
    let value = format!("\"{VERSION}\"");
    return Ok([head, value.as_bytes(), &tail[version.len()..]].concat());
  }
  let (head, tail) = config.split_at(start + 1);
  let indent = &tail[..tail.len() - tail.trim_ascii_start().len()];
  let separator = if raw.is_empty() { "" } else { "," };
  let field = format!("\"version\": \"{VERSION}\"{separator}");
  Ok([head, indent, field.as_bytes(), tail].concat())
}

/// `MAJOR.MINOR.PATCH` as comparable numbers, written as a release tag writes them: `+1` and `01`
/// parse as numbers but name no tag.
fn release(version: &str) -> Option<[u64; 3]> {
  let mut parts = version.split('.').map(|part| {
    let number: u64 = part.parse().ok()?;
    (number.to_string() == part).then_some(number)
  });
  let release = [parts.next()??, parts.next()??, parts.next()??];
  parts.next().is_none().then_some(release)
}

/// The command that installs `version`, for error messages and warnings.
pub fn install_command(version: &str) -> String {
  format!(
    "cargo install --git https://github.com/H1V35/hivex --tag v{version} --locked hivex --bin hivex --force"
  )
}

/// The release pinned in the project's `hivex.json`, if it has one.
pub fn pinned_version(root: &Path) -> Result<Option<String>> {
  let path = root.join(CONFIG);
  let Ok(text) = fs::read(&path) else {
    return Ok(None);
  };
  let config = config_object(&text)?;
  let Some(version) = config.get("version") else {
    return Ok(None);
  };
  version
    .as_str()
    .filter(|version| release(version).is_some())
    .map(|version| Some(version.to_owned()))
    .ok_or_else(|| {
      error(
        "INVALID_CONFIG",
        "hivex.json version must be MAJOR.MINOR.PATCH",
      )
    })
}

/// The warning other commands carry when the project pins another release. Source selection
/// reports an invalid configuration, so it is not repeated here.
pub fn version_warning(root: &Path) -> Option<Value> {
  let pinned = pinned_version(root).ok().flatten()?;
  (pinned != VERSION).then(|| {
    let install = install_command(&pinned);
    json!({"installed": VERSION, "pinned": pinned, "install": install})
  })
}

fn version_mismatch(pinned: &str) -> HiveXError {
  error(
    "VERSION_MISMATCH",
    format!(
      "This project pins HiveX {pinned}, but {VERSION} is installed. Install it with: {}",
      install_command(pinned)
    ),
  )
  .with_details(json!({"installed": VERSION, "pinned": pinned}))
}

/// `update` moves the pin to this release, but never back to an older one.
fn pin_operation(root: &Path) -> Result<Option<FileOperation>> {
  let target = destination(root, CONFIG, DestinationKind::File)?;
  if !target.exists {
    return Ok(None);
  }
  let pinned = pinned_version(root)?;
  if let Some(pinned) = &pinned
    && release(pinned) > release(VERSION)
  {
    return Err(version_mismatch(pinned));
  }
  let config = pinned_config(&read_existing(&target, CONFIG)?)?;
  Ok(Some(FileOperation {
    absolute_path: target.absolute_path,
    content: Content::Bytes(config),
    path: CONFIG.to_owned(),
    state: if pinned.as_deref() == Some(VERSION) {
      OperationState::Preserved
    } else {
      OperationState::Updated
    },
  }))
}

/// New Markdown under `docs/` records its creation day.
fn is_dated(path: &str) -> bool {
  path.starts_with("docs/")
    && Path::new(path)
      .extension()
      .is_some_and(|extension| extension == "md")
}

/// Today's UTC date as `YYYY-MM-DD`.
fn creation_date() -> Result<String> {
  let elapsed = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map_err(|_| error("INIT_DATE_FAILED", "The system clock is before 1970"))?;
  Ok(civil_date(elapsed.as_secs() / 86_400))
}

/// Markdown without frontmatter is installed unchanged. LF and CRLF frontmatter are both dated,
/// keeping the file's line endings.
fn dated_template(bytes: &[u8], created_at: &str) -> Vec<u8> {
  let Ok(text) = std::str::from_utf8(bytes) else {
    return bytes.to_vec();
  };
  let newline = if text.starts_with("---\r\n") {
    "\r\n"
  } else {
    "\n"
  };
  let Some((header, body)) = text
    .strip_prefix(&format!("---{newline}"))
    .and_then(|text| text.split_once(&format!("{newline}---{newline}")))
  else {
    return bytes.to_vec();
  };
  let mut metadata = header
    .split(newline)
    .filter(|line| {
      !["created_at:", "updated_at:", "archived_at:"]
        .iter()
        .any(|key| line.starts_with(key))
    })
    .map(str::to_owned)
    .collect::<Vec<_>>();
  let date_position = metadata
    .iter()
    .position(|line| line.starts_with("tags:") || line.starts_with("source:"))
    .unwrap_or(metadata.len());
  metadata.insert(date_position, format!("created_at: {created_at}"));
  format!(
    "---{newline}{}{newline}---{newline}{body}",
    metadata.join(newline)
  )
  .into_bytes()
}

/// The managed rule appended to `.gitignore`. `update` also removes the former link rule; `init`
/// keeps it, because it also keeps the former links, which Windows could not check out if committed.
fn ignore_operation(root: &Path, refresh: bool) -> Result<FileOperation> {
  let relative_path = IGNORE_FILE;
  let retired: &[&str] = if refresh { &[FORMER_LINK_RULE] } else { &[] };
  let target = destination(root, relative_path, DestinationKind::File)?;
  let existing = if target.exists {
    Some(read_existing(&target, relative_path)?)
  } else {
    None
  };
  let (bytes, state) = match ignore_update(existing.as_deref(), retired) {
    Some(bytes) => (
      bytes,
      if target.exists {
        OperationState::Updated
      } else {
        OperationState::Created
      },
    ),
    None if target.exists => (existing.unwrap_or_default(), OperationState::Preserved),
    None => (existing.unwrap_or_default(), OperationState::Created),
  };
  Ok(FileOperation {
    absolute_path: target.absolute_path,
    content: Content::Bytes(bytes),
    path: relative_path.to_owned(),
    state,
  })
}

/// This release's skills section of `AGENTS.md`, its markers included, with LF line endings.
fn skills_section() -> String {
  let start = AGENTS_TEMPLATE
    .find(SKILLS_START)
    .expect("the bundled AGENTS.md marks its skills section");
  let end = AGENTS_TEMPLATE
    .find(SKILLS_END)
    .expect("the bundled AGENTS.md closes its skills section")
    + SKILLS_END.len();
  AGENTS_TEMPLATE[start..end].replace("\r\n", "\n")
}

/// The byte offset of the last root level-two `Relationships` heading, which must stay the final
/// section, as the Markdown parser sees it: never one inside code, an HTML block, a quote or a list.
fn relationships_heading(text: &str) -> Option<usize> {
  let mut depth = 0usize;
  let mut heading = None;
  let mut current: Option<(usize, String)> = None;
  for (event, range) in Parser::new(text).into_offset_iter() {
    match event {
      Event::Start(tag) => {
        if depth == 0
          && let Tag::Heading {
            level: HeadingLevel::H2,
            ..
          } = tag
        {
          current = Some((range.start, String::new()));
        }
        depth += 1;
      }
      Event::End(_) => {
        depth = depth.saturating_sub(1);
        if depth == 0
          && let Some((start, title)) = current.take()
          && title.trim() == "Relationships"
        {
          heading = Some(start);
        }
      }
      Event::Text(title) | Event::Code(title) => {
        if let Some((_, collected)) = current.as_mut() {
          collected.push_str(&title);
        }
      }
      _ => {}
    }
  }
  heading
}

/// What `prefix` needs to end with a blank line before a new block, unless it is empty.
fn blank_line_after(prefix: &str, newline: &str) -> String {
  match prefix {
    "" => String::new(),
    _ if prefix.ends_with(&format!("{newline}{newline}")) => String::new(),
    _ if prefix.ends_with('\n') => newline.to_owned(),
    _ => newline.repeat(2),
  }
}

/// `bytes` with this release's skills section, in the file's line endings: replaced between its
/// markers, or added after a blank line before a final `## Relationships` section, which must stay
/// last, or else at the end, keeping every other byte. `None` when it is already current, or the
/// file is not UTF-8 text, which HiveX leaves as it is.
fn skills_update(bytes: &[u8]) -> Result<Option<Vec<u8>>> {
  let Ok(text) = std::str::from_utf8(bytes) else {
    return Ok(None);
  };
  let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
  let section = skills_section().replace('\n', newline);
  let markers = (
    text.matches(SKILLS_START).count(),
    text.matches(SKILLS_END).count(),
  );
  let updated = match (markers, text.find(SKILLS_START), text.find(SKILLS_END)) {
    ((1, 1), Some(start), Some(end)) if start < end => format!(
      "{}{section}{}",
      &text[..start],
      &text[end + SKILLS_END.len()..]
    ),
    ((0, 0), ..) => match relationships_heading(text) {
      Some(heading) => {
        let (prefix, rest) = text.split_at(heading);
        let separator = blank_line_after(prefix, newline);
        format!("{prefix}{separator}{section}{newline}{newline}{rest}")
      }
      None => format!(
        "{text}{}{section}{newline}",
        blank_line_after(text, newline)
      ),
    },
    _ => {
      return Err(error(
        "INVALID_AGENTS",
        format!(
          "{AGENTS} must keep one pair of HiveX skills markers, {SKILLS_START} and then {SKILLS_END}, or none"
        ),
      ));
    }
  };
  Ok((updated != text).then(|| updated.into_bytes()))
}

/// The existing `AGENTS.md` with this release's skills section, which is all of it HiveX manages.
fn agents_operation(root: &Path) -> Result<Option<FileOperation>> {
  let target = destination(root, AGENTS, DestinationKind::File)?;
  if !target.exists {
    return Ok(None);
  }
  let existing = read_existing(&target, AGENTS)?;
  let (bytes, state) = match skills_update(&existing)? {
    Some(bytes) => (bytes, OperationState::Updated),
    None => (existing, OperationState::Preserved),
  };
  Ok(Some(FileOperation {
    absolute_path: target.absolute_path,
    content: Content::Bytes(bytes),
    path: AGENTS.to_owned(),
    state,
  }))
}

/// `init`'s existing `AGENTS.md` with the skills section; a created one has it from the template.
fn with_skills_section(root: &Path, operations: &mut [FileOperation]) -> Result<()> {
  if let Some(operation) = operations
    .iter_mut()
    .find(|operation| operation.path == AGENTS && operation.state == OperationState::Preserved)
    && let Some(found) = agents_operation(root)?
  {
    *operation = found;
  }
  Ok(())
}

fn read_existing(target: &Destination, relative_path: &str) -> Result<Vec<u8>> {
  fs::read(&target.absolute_path).map_err(|read_error| {
    error(
      "INIT_READ_FAILED",
      format!("Unable to read {relative_path}: {read_error}"),
    )
  })
}

fn skill_operations(root: &Path, refresh: bool) -> Result<Vec<FileOperation>> {
  let mut names: Vec<_> = SKILL_FILES
    .iter()
    .map(|(path, _)| skill_name(path))
    .collect();
  names.dedup();
  let mut operations = Vec::new();
  for name in names {
    let files: Vec<_> = SKILL_FILES
      .iter()
      .filter(|(path, _)| skill_name(path) == name)
      .collect();
    for base in SKILL_DIRECTORIES {
      operations.extend(skill_directory_operations(root, base, &files, refresh)?);
    }
  }
  Ok(operations)
}

/// One skill's files, never empty, below `base`. `init` leaves a link in place of the skill alone; `update`
/// replaces a former npm link or Claude's former link to the copy in `.agents/skills` with a
/// copy, and leaves any other Claude link to the project.
fn skill_directory_operations(
  root: &Path,
  base: &str,
  files: &[&(&str, &[u8])],
  refresh: bool,
) -> Result<Vec<FileOperation>> {
  let name = skill_name(files[0].0);
  let directory = format!("{base}/{name}");
  let target = destination(root, &directory, DestinationKind::Link)?;
  let linked = target.exists
    && fs::symlink_metadata(&target.absolute_path).is_ok_and(|entry| entry.is_symlink());
  if !linked {
    return files
      .iter()
      .map(|(path, bytes)| file_operation(root, &format!("{base}/{path}"), bytes, refresh))
      .collect();
  }
  // The copy may be missing, or itself a link the same update replaces.
  let copy = resolved(&root.join(SKILL_DIRECTORIES[0]).join(name));
  let former = base == SKILL_DIRECTORIES[0]
    || fs::read_link(&target.absolute_path)
      .is_ok_and(|link| resolved(&root.join(base).join(without_verbatim_prefix(link))) == copy);
  let unlink = FileOperation {
    absolute_path: target.absolute_path,
    content: Content::Unlink,
    path: directory,
    state: if refresh && former {
      OperationState::Updated
    } else {
      OperationState::Preserved
    },
  };
  if unlink.state == OperationState::Preserved {
    return Ok(vec![unlink]);
  }
  let mut operations = vec![unlink];
  for (path, bytes) in files {
    let relative = format!("{base}/{path}");
    let absolute_path = normalize_path(&root.join(&relative));
    // The link is removed first, so its copies are planned without a destination check.
    if !absolute_path.starts_with(root) {
      return Err(error(
        "INVALID_DESTINATION",
        format!("Initialization path escapes the project root: {relative}"),
      ));
    }
    operations.push(FileOperation {
      absolute_path,
      content: Content::Bytes(bytes.to_vec()),
      path: relative,
      state: OperationState::Created,
    });
  }
  Ok(operations)
}

/// `path` with its longest existing ancestor canonicalized, so two spellings of a partly missing
/// path, such as a Windows short 8.3 name, compare equal.
fn resolved(path: &Path) -> Option<PathBuf> {
  let path = normalize_path(path);
  path.ancestors().find_map(|ancestor| {
    let canonical = fs::canonicalize(ancestor).ok()?;
    Some(canonical.join(path.strip_prefix(ancestor).ok()?))
  })
}

fn file_operation(root: &Path, path: &str, bytes: &[u8], refresh: bool) -> Result<FileOperation> {
  let target = destination(root, path, DestinationKind::File)?;
  let current = target.exists && read_existing(&target, path)? == bytes;
  Ok(FileOperation {
    state: match (target.exists, current) {
      (false, _) => OperationState::Created,
      (true, false) if refresh => OperationState::Updated,
      _ => OperationState::Preserved,
    },
    absolute_path: target.absolute_path,
    content: Content::Bytes(bytes.to_vec()),
    path: path.to_owned(),
  })
}

fn write_operations(operations: &[FileOperation]) -> Result<()> {
  let mut paths = std::collections::BTreeSet::new();
  if let Some(conflict) = operations
    .iter()
    .find(|operation| !paths.insert(&operation.path))
  {
    return Err(error(
      "INVALID_DESTINATION",
      format!("Two installed files share a destination: {}", conflict.path),
    ));
  }
  for operation in operations {
    if operation.state != OperationState::Preserved {
      write_operation(operation).map_err(|write_error| {
        error(
          "INIT_WRITE_FAILED",
          format!("Unable to write {}: {write_error}", operation.path),
        )
      })?;
    }
  }
  for operation in operations {
    if operation.state == OperationState::Removed {
      remove_empty_parents(&operation.absolute_path);
    }
  }
  Ok(())
}

/// Directories emptied by a removed file go too; `remove_dir` keeps any that still hold files.
fn remove_empty_parents(path: &Path) {
  for directory in path.ancestors().skip(1) {
    if directory.ends_with(".agents") || directory.ends_with(".claude") {
      return;
    }
    if fs::remove_dir(directory).is_err() {
      return;
    }
  }
}

fn write_operation(operation: &FileOperation) -> std::io::Result<()> {
  if let Some(parent) = operation.absolute_path.parent() {
    fs::create_dir_all(parent)?;
  }
  let bytes = match &operation.content {
    // A directory link is a file on Unix and a directory on Windows.
    Content::Unlink => {
      return fs::remove_file(&operation.absolute_path)
        .or_else(|_| fs::remove_dir(&operation.absolute_path));
    }
    Content::Remove => return fs::remove_file(&operation.absolute_path),
    Content::Bytes(bytes) => bytes,
  };
  if operation.state == OperationState::Updated {
    fs::write(&operation.absolute_path, bytes)?;
  } else {
    // Never replace a file that appeared after planning.
    OpenOptions::new()
      .write(true)
      .create_new(true)
      .open(&operation.absolute_path)?
      .write_all(bytes)?;
  }
  Ok(())
}

/// A host CLI that never finishes would otherwise hold `init` or `update` with it.
const HOST_COMMAND_LIMIT: Duration = Duration::from_secs(120);
/// What stopping a host that passed its limit may take, and then reaping each stopped process.
const STOP_LIMIT: Duration = Duration::from_secs(5);
const REAP_LIMIT: Duration = Duration::from_secs(1);

fn run_quietly(program: &std::ffi::OsStr, args: &[&str]) -> std::io::Result<Output> {
  #[cfg(unix)]
  let kill_tree = |id| Some(kill_group(id));
  #[cfg(windows)]
  let kill_tree = system_taskkill;
  run_within(
    Command::new(program).args(args),
    host_command_limit(),
    kill_tree,
  )
}

/// `HIVEX_HOST_COMMAND_LIMIT_MS` shortens the limit so contract tests can reach it with the
/// release executable (owner, 2026-12-10, #300).
fn host_command_limit() -> Duration {
  limit_from(std::env::var("HIVEX_HOST_COMMAND_LIMIT_MS").ok().as_deref())
}

/// The override only shortens the limit; anything else leaves it at two minutes.
fn limit_from(milliseconds: Option<&str>) -> Duration {
  milliseconds
    .and_then(|value| value.parse().ok())
    .map_or(HOST_COMMAND_LIMIT, |value| {
      Duration::from_millis(value).min(HOST_COMMAND_LIMIT)
    })
}

/// Runs `command` until its output ends and it exits, for at most `limit` in all; past it, tries
/// to stop the command with what it started and fails with `TimedOut`, carrying `STILL_RUNNING`
/// when the stop could not be confirmed.
fn run_within(
  command: &mut Command,
  limit: Duration,
  kill_tree: fn(u32) -> Option<Command>,
) -> std::io::Result<Output> {
  #[cfg(unix)]
  std::os::unix::process::CommandExt::process_group(command, 0);
  let mut child = command
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::null())
    .spawn()?;
  let stdout = child.stdout.take().expect("stdout is piped");
  let (sender, receiver) = mpsc::sync_channel(16);
  thread::spawn(move || send_output(stdout, &sender));
  let deadline = Instant::now() + limit;
  // This side owns what was read, so passing the limit frees it even while the reader waits.
  let mut bytes = Vec::new();
  let ended = collect(&receiver, deadline, &mut bytes);
  drop(receiver);
  // The host is reaped only once its output has ended, so until then its id still names its
  // process group and the tree `stop` reaches.
  if let Some(read) = ended
    && let Some(status) = wait_until(&mut child, deadline)?
  {
    return read.map(|()| Output {
      status,
      stdout: bytes,
      stderr: Vec::new(),
    });
  }
  drop(bytes);
  if stop(&mut child, kill_tree) {
    Err(std::io::ErrorKind::TimedOut.into())
  } else {
    Err(std::io::Error::new(
      std::io::ErrorKind::TimedOut,
      STILL_RUNNING,
    ))
  }
}

/// Why a command that passed its limit is reported `stillRunning` rather than `timedOut`.
const STILL_RUNNING: &str = "the host could not be confirmed stopped";

type Chunk = std::io::Result<Vec<u8>>;

/// Appends the chunks `receiver` gets to `bytes` until the empty chunk that ends the output, or
/// `None` at `deadline`, which it checks before every chunk so a busy output cannot outlast it.
fn collect(
  receiver: &mpsc::Receiver<Chunk>,
  deadline: Instant,
  bytes: &mut Vec<u8>,
) -> Option<std::io::Result<()>> {
  loop {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
      return None;
    }
    match receiver.recv_timeout(remaining) {
      Ok(Ok(chunk)) if chunk.is_empty() => return Some(Ok(())),
      Ok(Ok(chunk)) => bytes.extend_from_slice(&chunk),
      Ok(Err(error)) => return Some(Err(error)),
      Err(_) => return None,
    }
  }
}

/// Sends `stdout` in chunks, then an empty chunk at its end. It stops reading, closing the pipe,
/// at the first chunk nobody receives any more.
fn send_output(mut stdout: impl Read, sender: &mpsc::SyncSender<Chunk>) {
  let mut chunk = [0; 8192];
  loop {
    let message = match stdout.read(&mut chunk) {
      Ok(read) => Ok(chunk[..read].to_vec()),
      Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
      Err(error) => Err(error),
    };
    let last = !matches!(&message, Ok(bytes) if !bytes.is_empty());
    if sender.send(message).is_err() || last {
      return;
    }
  }
}

/// The exit status once `child` exits, or `None` if it still runs at `deadline`.
fn wait_until(
  child: &mut std::process::Child,
  deadline: Instant,
) -> std::io::Result<Option<std::process::ExitStatus>> {
  loop {
    if let Some(status) = child.try_wait()? {
      return Ok(Some(status));
    }
    if Instant::now() >= deadline {
      return Ok(None);
    }
    #[expect(
      clippy::disallowed_methods,
      reason = "nothing signals the exit of a process that closed its output and keeps running"
    )]
    thread::sleep(Duration::from_millis(20));
  }
}

/// The command that kills the host with `id` and what it started, its process group.
#[cfg(unix)]
fn kill_group(id: u32) -> Command {
  let mut command = Command::new("/bin/kill");
  command.args(["-s", "KILL", "--", &format!("-{id}")]);
  command
}

/// The command that kills the host with `id` and its process tree, through the system's own
/// `taskkill`; there is none without an absolute `SystemRoot`.
#[cfg(windows)]
fn system_taskkill(id: u32) -> Option<Command> {
  let mut command = Command::new(taskkill_path(std::env::var_os("SystemRoot"))?);
  command.args(["/F", "/T", "/PID", &id.to_string()]);
  Some(command)
}

#[cfg(windows)]
fn taskkill_path(root: Option<std::ffi::OsString>) -> Option<PathBuf> {
  let root = PathBuf::from(root?);
  root
    .is_absolute()
    .then(|| root.join(r"System32\taskkill.exe"))
}

/// Tries to stop the unreaped host with the command `kill_tree` gives. That command has
/// `STOP_LIMIT` and each process it then kills `REAP_LIMIT`. `true` only when there was a command,
/// it succeeded and the host was reaped.
fn stop(child: &mut std::process::Child, kill_tree: fn(u32) -> Option<Command>) -> bool {
  let deadline = Instant::now() + STOP_LIMIT;
  let tree = kill_tree(child.id());
  let mut stopped = false;
  if let Some(mut tree) = tree
    && let Ok(mut stopper) = tree
      .stdin(Stdio::null())
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .spawn()
  {
    if let Ok(Some(status)) = wait_until(&mut stopper, deadline) {
      stopped = status.success();
    } else {
      let _ = stopper.kill();
      let _ = wait_until(&mut stopper, Instant::now() + REAP_LIMIT);
    }
  }
  let _ = child.kill();
  let reaped = matches!(wait_until(child, Instant::now() + REAP_LIMIT), Ok(Some(_)));
  stopped && reaped
}

/// The plugin status for a host command that failed.
fn failure(error: &std::io::Error) -> &'static str {
  match error.kind() {
    std::io::ErrorKind::NotFound => "missing",
    std::io::ErrorKind::TimedOut if error.get_ref().is_some() => "stillRunning",
    std::io::ErrorKind::TimedOut => "timedOut",
    _ => "failed",
  }
}

#[cfg(unix)]
fn run_host(host: &str, args: &[&str]) -> std::io::Result<Output> {
  run_quietly(host.as_ref(), args)
}

/// npm installs `.cmd` shims on Windows, which `Command` starts only by their full name.
#[cfg(windows)]
fn run_host(host: &str, args: &[&str]) -> std::io::Result<Output> {
  let program = std::env::var_os("PATH")
    .iter()
    .flat_map(std::env::split_paths)
    .flat_map(|directory| {
      ["exe", "cmd", "bat"].map(|extension| directory.join(host).with_extension(extension))
    })
    .find(|path| path.is_file())
    .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))?;
  run_quietly(program.as_os_str(), args)
}

/// `None` once every step succeeded, otherwise the status of the first step that failed.
fn run_steps(host: &str, steps: &[&[&str]]) -> Option<&'static str> {
  for args in steps {
    match run_host(host, args) {
      Ok(output) if output.status.success() => {}
      Ok(_) => return Some("failed"),
      Err(error) => return Some(failure(&error)),
    }
  }
  None
}

/// Installing again would replace Codex's copy and re-enable a plugin the owner disabled, so
/// `init` leaves an installed ponytail alone.
fn install_status(host: &str, steps: &[&[&str]]) -> &'static str {
  // shortcut: finds the plugin id in the JSON listing; parse it if a host changes that format.
  let listed =
    |output: &Output| String::from_utf8_lossy(&output.stdout).contains("\"ponytail@ponytail\"");
  match run_host(host, &["plugin", "list", "--json"]) {
    Ok(output) if output.status.success() && listed(&output) => "current",
    Ok(output) if output.status.success() => update_status(host, steps),
    Ok(_) => "failed",
    Err(error) => failure(&error),
  }
}

fn update_status(host: &str, steps: &[&[&str]]) -> &'static str {
  run_steps(host, steps).unwrap_or("current")
}

type HostStatus = fn(&str, &[&[&str]]) -> &'static str;

fn plugins(hosts: &[HostSteps], status: HostStatus) -> Value {
  hosts
    .iter()
    .map(|(host, steps)| json!({"host": host, "plugin": "ponytail", "status": status(host, steps)}))
    .collect()
}

fn report(
  command: &str,
  operations: &[FileOperation],
  hosts: &[HostSteps],
  status: HostStatus,
) -> Value {
  let paths = |state| {
    let mut paths: Vec<_> = operations
      .iter()
      .filter(|operation| operation.state == state)
      .map(|operation| operation.path.as_str())
      .collect();
    paths.sort_by(|left, right| {
      (left.to_ascii_lowercase(), left).cmp(&(right.to_ascii_lowercase(), right))
    });
    paths
  };
  json!({
    "command": command,
    "created": paths(OperationState::Created),
    "modelCalls": 0,
    "plugins": plugins(hosts, status),
    "preserved": paths(OperationState::Preserved),
    "removed": paths(OperationState::Removed),
    "updated": paths(OperationState::Updated),
  })
}

/// Prepare the missing foundation files, skill copies for every agent and ignore rules of the project
/// at `root`, and the skills section of its `AGENTS.md`, without changing anything else that
/// exists, and install the ponytail plugin in Claude and Codex.
pub fn initialize(root: &str) -> Result<Value> {
  let root = project_root(root)?;
  // Retained state must not hide a symlink or a conflicting `.hivex` entry.
  destination(&root, ".hivex/.gitignore", DestinationKind::File)?;
  if let Some(pinned) = pinned_version(&root)?.filter(|pinned| pinned != VERSION) {
    return Err(version_mismatch(&pinned));
  }
  let mut operations = template_operations(&root)?;
  with_skills_section(&root, &mut operations)?;
  operations.extend(managed_operations(&root, false)?);
  write_operations(&operations)?;
  Ok(report(
    "init",
    &operations,
    &PONYTAIL_INSTALL,
    install_status,
  ))
}

/// Bring the managed parts of the project at `root` up to this release: the skill copies for
/// every agent, the ignore rules, the skills section of `AGENTS.md`, the pinned version and the
/// ponytail plugin. Project files are neither created nor otherwise changed.
pub fn update(root: &str) -> Result<Value> {
  let root = project_root(root)?;
  destination(&root, ".hivex/.gitignore", DestinationKind::File)?;
  // The configuration is checked first, as `init` does, so its error is the one reported.
  let pin = pin_operation(&root)?;
  let mut operations = managed_operations(&root, true)?;
  operations.extend(agents_operation(&root)?);
  operations.extend(pin);
  write_operations(&operations)?;
  Ok(report(
    "update",
    &operations,
    &PONYTAIL_UPDATE,
    update_status,
  ))
}

fn managed_operations(root: &Path, refresh: bool) -> Result<Vec<FileOperation>> {
  let mut operations = skill_operations(root, refresh)?;
  let planned: Vec<String> = operations
    .iter()
    .map(|operation| operation.path.clone())
    .collect();
  let installed: Vec<String> = operations
    .iter()
    .filter(|operation| !matches!(operation.content, Content::Unlink))
    .map(|operation| operation.path.clone())
    .collect();
  let previous = previous_inventory(root)?;
  let recorded = if refresh {
    operations.extend(retired_operations(root, &previous, &planned)?);
    installed
  } else {
    // `init` removes nothing, so what an earlier release installed stays recorded.
    let still_present = previous
      .into_iter()
      .filter(|path| fs::symlink_metadata(root.join(path)).is_ok())
      .filter(|path| !installed.contains(path));
    installed.iter().cloned().chain(still_present).collect()
  };
  operations.push(inventory_operation(root, &recorded)?);
  operations.push(ignore_operation(root, refresh)?);
  Ok(operations)
}

/// A path inside the managed trees: a file below `.agents/skills/<skill>/` or
/// `.claude/skills/<skill>/`, or Claude's former link `.claude/skills/<skill>`.
fn managed_path(path: &str) -> bool {
  let parts: Vec<_> = path.split('/').collect();
  let plain = parts
    .iter()
    .all(|part| !part.is_empty() && !matches!(*part, "." | "..") && !part.contains(['\\', ':']));
  plain
    && matches!(
      parts.as_slice(),
      [".agents", "skills", _, _, ..] | [".claude", "skills", _, ..]
    )
}

/// The managed paths a previous release installed: its inventory, or, in a project initialized
/// before inventories existed, the bundled skill files and links that are present.
fn previous_inventory(root: &Path) -> Result<Vec<String>> {
  let invalid = || {
    error(
      "INVALID_CONFIG",
      format!("{MANAGED} must list paths inside .agents/skills or .claude/skills"),
    )
  };
  if let Ok(bytes) = fs::read(root.join(MANAGED)) {
    let paths: Vec<String> = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
    return if paths.iter().all(|path| managed_path(path)) {
      Ok(paths)
    } else {
      Err(invalid())
    };
  }
  let files = SKILL_FILES
    .iter()
    .map(|(path, _)| format!(".agents/skills/{path}"));
  let links = SKILL_FILES
    .iter()
    .map(|(path, _)| format!(".claude/skills/{}", skill_name(path)));
  let mut paths: Vec<String> = files
    .chain(links)
    .filter(|path| fs::symlink_metadata(root.join(path)).is_ok())
    .collect();
  paths.dedup();
  Ok(paths)
}

/// Remove the managed files and Claude's former links that the installed release no longer
/// provides. A path the release still plans stays, as do a former link now holding its copies and
/// the files below a link the project put in place of a copy, which are no longer HiveX's.
fn retired_operations(
  root: &Path,
  previous: &[String],
  planned: &[String],
) -> Result<Vec<FileOperation>> {
  let mut operations = Vec::new();
  for path in previous {
    let directory = format!("{path}/");
    if planned.iter().any(|kept| {
      kept == path || kept.starts_with(&directory) || path.starts_with(&format!("{kept}/"))
    }) {
      continue;
    }
    let link = path.starts_with(".claude/") && path.matches('/').count() == 2;
    let kind = if link {
      DestinationKind::Link
    } else {
      DestinationKind::File
    };
    let target = destination(root, path, kind)?;
    let Ok(entry) = fs::symlink_metadata(&target.absolute_path) else {
      continue;
    };
    let content = match link {
      true if entry.is_symlink() || entry.is_dir() => Content::Unlink,
      false if entry.is_file() => Content::Remove,
      _ => continue,
    };
    operations.push(FileOperation {
      absolute_path: target.absolute_path,
      content,
      path: path.clone(),
      state: OperationState::Removed,
    });
  }
  Ok(operations)
}

fn inventory_operation(root: &Path, installed: &[String]) -> Result<FileOperation> {
  let mut paths = installed.to_vec();
  paths.sort();
  let mut bytes = serde_json::to_vec_pretty(&paths)?;
  bytes.push(b'\n');
  let target = destination(root, MANAGED, DestinationKind::File)?;
  let current = target.exists && read_existing(&target, MANAGED)? == bytes;
  Ok(FileOperation {
    state: match (target.exists, current) {
      (false, _) => OperationState::Created,
      (true, false) => OperationState::Updated,
      _ => OperationState::Preserved,
    },
    absolute_path: target.absolute_path,
    content: Content::Bytes(bytes),
    path: MANAGED.to_owned(),
  })
}

fn validate_destination_component(
  metadata: &fs::Metadata,
  relative_path: &str,
  is_final: bool,
  kind: DestinationKind,
) -> Result<()> {
  let preserved_link = is_final && kind == DestinationKind::Link;
  if metadata.file_type().is_symlink() && !preserved_link {
    return Err(error(
      "INVALID_DESTINATION",
      format!("Initialization path must not use symlinks: {relative_path}"),
    ));
  }
  let valid_leaf = if preserved_link {
    metadata.is_dir() || metadata.file_type().is_symlink()
  } else {
    metadata.is_file()
  };
  if (!is_final && !metadata.is_dir()) || (is_final && !valid_leaf) {
    return Err(error(
      "INVALID_DESTINATION",
      format!("Initialization path has an incompatible type: {relative_path}"),
    ));
  }
  Ok(())
}

#[cfg(all(test, unix))]
mod tests {
  use super::{HOST_COMMAND_LIMIT, limit_from, run_within};

  fn run_within_tree(
    command: &mut Command,
    limit: Duration,
  ) -> std::io::Result<std::process::Output> {
    run_within(command, limit, |id| Some(super::kill_group(id)))
  }
  use std::process::Command;
  use std::time::{Duration, Instant};

  fn sh(script: &str) -> Command {
    let mut command = Command::new("sh");
    command.args(["-c", script]);
    command
  }

  #[test]
  fn a_host_that_closes_its_output_and_keeps_running_is_stopped_at_its_limit() {
    let started = Instant::now();
    let error = run_within_tree(
      &mut sh("exec >&-; exec sleep 60"),
      Duration::from_millis(200),
    )
    .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
    assert!(
      started.elapsed() < Duration::from_secs(30),
      "took {:?}",
      started.elapsed()
    );
  }

  #[test]
  fn what_a_host_started_is_stopped_with_it() {
    let pid_file = std::env::temp_dir().join(format!("hivex-host-{}", std::process::id()));
    let mut command = sh("sleep 60 & echo $! > \"$1\"; exit 0");
    command.arg("sh").arg(&pid_file);
    let result = run_within_tree(&mut command, Duration::from_millis(200));
    let pid = std::fs::read_to_string(&pid_file);
    let _ = std::fs::remove_file(&pid_file);
    assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::TimedOut);
    let pid = pid.unwrap();
    let started = Instant::now();
    // The stopped process may linger as a zombie until its new parent reaps it.
    while let Ok(state) = Command::new("ps")
      .args(["-o", "stat=", "-p", pid.trim()])
      .output()
    {
      let state = String::from_utf8_lossy(&state.stdout);
      if state.trim().is_empty() || state.trim().starts_with('Z') {
        return;
      }
      assert!(
        started.elapsed() < Duration::from_secs(10),
        "{pid} still runs: {state}"
      );
      #[expect(
        clippy::disallowed_methods,
        reason = "polls the process state; the deadline above only bounds a failure"
      )]
      std::thread::sleep(Duration::from_millis(20));
    }
    panic!("ps did not run");
  }

  #[test]
  fn the_override_only_shortens_the_limit() {
    assert_eq!(limit_from(Some("2000")), Duration::from_secs(2));
    assert_eq!(limit_from(Some("600000")), HOST_COMMAND_LIMIT);
    assert_eq!(limit_from(Some("soon")), HOST_COMMAND_LIMIT);
    assert_eq!(limit_from(None), HOST_COMMAND_LIMIT);
  }

  /// Gives one chunk, then fails the test if it is read again.
  struct OneChunk(bool);

  impl std::io::Read for OneChunk {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
      assert!(!self.0, "read again after nobody received the output");
      self.0 = true;
      buffer[0] = b'y';
      Ok(1)
    }
  }

  #[test]
  fn output_nobody_receives_stops_being_read() {
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    drop(receiver);
    super::send_output(OneChunk(false), &sender);
    let (sender, receiver) = std::sync::mpsc::sync_channel(4);
    super::send_output(&b"listed"[..], &sender);
    drop(sender);
    let chunks: Vec<Vec<u8>> = receiver.iter().map(Result::unwrap).collect();
    assert_eq!(chunks, [b"listed".to_vec(), Vec::new()]);
  }

  #[test]
  fn queued_output_does_not_outlast_the_deadline() {
    let (sender, receiver) = std::sync::mpsc::sync_channel(4);
    sender.send(Ok(b"busy".to_vec())).unwrap();
    sender.send(Ok(Vec::new())).unwrap();
    let mut bytes = Vec::new();
    assert!(super::collect(&receiver, Instant::now(), &mut bytes).is_none());
    assert_eq!(bytes, b"");
    let later = Instant::now() + Duration::from_secs(60);
    assert!(matches!(
      super::collect(&receiver, later, &mut bytes),
      Some(Ok(()))
    ));
    assert_eq!(bytes, b"busy");
  }

  #[test]
  fn a_stop_that_fails_is_reported_still_running() {
    let failing = |_| Some(Command::new("false"));
    let error = super::run_within(
      &mut sh("exec >&-; exec sleep 60"),
      Duration::from_millis(200),
      failing,
    )
    .unwrap_err();
    assert_eq!(super::failure(&error), "stillRunning");
    let missing = |_| None;
    let error = super::run_within(
      &mut sh("exec >&-; exec sleep 60"),
      Duration::from_millis(200),
      missing,
    )
    .unwrap_err();
    assert_eq!(super::failure(&error), "stillRunning");
  }

  #[test]
  fn a_host_command_that_finishes_keeps_its_output_and_status() {
    let output = run_within_tree(&mut sh("echo listed; exit 3"), Duration::from_secs(60)).unwrap();
    assert_eq!(output.stdout, b"listed\n");
    assert_eq!(output.status.code(), Some(3));
  }
}

#[cfg(all(test, windows))]
mod windows_tests {
  use std::path::PathBuf;

  #[test]
  fn only_an_absolute_system_root_gives_taskkill() {
    assert_eq!(
      super::taskkill_path(Some(r"C:\Windows".into())),
      Some(PathBuf::from(r"C:\Windows\System32\taskkill.exe"))
    );
    assert_eq!(super::taskkill_path(Some("Windows".into())), None);
    assert_eq!(super::taskkill_path(Some("".into())), None);
    assert_eq!(super::taskkill_path(None), None);
  }
}
