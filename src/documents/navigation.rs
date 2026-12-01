use super::relations::{
  Anchor, DraftRelation, MAX_RELATIONS, RelationKind, anchors, by_id, named, parse,
};
use super::{
  Document, Project, Warning, has_uri_scheme, normalize_path, percent_decode, raw_line_ranges,
};
use crate::error::{HiveXError, Result};
use serde::Serialize;
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Which declarations of the queried document `relations` returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
  Outgoing,
  Incoming,
  Both,
}

impl Direction {
  pub fn parse(value: &str) -> Option<Self> {
    match value {
      "outgoing" => Some(Self::Outgoing),
      "incoming" => Some(Self::Incoming),
      "both" => Some(Self::Both),
      _ => None,
    }
  }

  fn includes(self, outgoing: bool, incoming: bool) -> bool {
    match self {
      Self::Outgoing => outgoing,
      Self::Incoming => incoming,
      Self::Both => outgoing || incoming,
    }
  }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reference {
  pub document: String,
  pub anchor: Option<String>,
  pub version: String,
  pub historical: bool,
  pub line_start: usize,
  pub line_end: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthoredRelation {
  pub kind: RelationKind,
  pub literal: &'static str,
  pub from: Reference,
  pub to: Reference,
  pub reason: String,
}

/// A result whose inner error is a target that resolves to no section: a target document that is
/// not a selected source, or an anchor that is missing or ambiguous.
type Resolution<T> = Result<Result<T>>;

fn invalid(source: &Document, line: usize, message: &str) -> HiveXError {
  HiveXError::new("INVALID_RELATION", message).with_details(json!({
    "document":source.id,"line":line,"version":source.hash
  }))
}

fn target_parts<'a>(
  source: &Document,
  raw: &'a str,
  line: usize,
) -> Result<(&'a str, Option<&'a str>)> {
  if raw.split('#').next().is_some_and(|path| path.contains('?'))
    || has_uri_scheme(raw)
    || Path::new(raw).is_absolute()
  {
    return Err(invalid(
      source,
      line,
      "Relations require a relative Markdown target",
    ));
  }
  let (path, anchor) = raw
    .split_once('#')
    .map_or((raw, None), |(path, anchor)| (path, Some(anchor)));
  if path.is_empty() && anchor.is_none()
    || anchor.is_some_and(|id| id.is_empty() || id.contains('#'))
  {
    return Err(invalid(
      source,
      line,
      "A relation target or anchor is empty or ambiguous",
    ));
  }
  Ok((path, anchor))
}

/// The normalized path a target names, inside the project or not, and its decoded anchor. A
/// malformed target is an error before [`selected`] decides whether the path resolves.
fn declared_target(
  project: &Project,
  source: &Document,
  raw: &str,
  line: usize,
) -> Result<(PathBuf, Option<String>)> {
  let (path, anchor) = target_parts(source, raw, line)?;
  let decoded =
    percent_decode(path).ok_or_else(|| invalid(source, line, "Invalid target percent encoding"))?;
  if Path::new(&decoded).is_absolute() || decoded.contains('\\') {
    return Err(invalid(
      source,
      line,
      "Relations require a relative Markdown target",
    ));
  }
  let anchor = anchor
    .map(|id| percent_decode(id).ok_or_else(|| invalid(source, line, "Invalid anchor encoding")))
    .transpose()?;
  let source_path = project.root.join(&source.id);
  let absolute = if decoded.is_empty() {
    source_path
  } else {
    source_path.parent().expect("source has root").join(decoded)
  };
  Ok((normalize_path(&absolute), anchor))
}

/// The selected source at a normalized `path`; an error when it escapes the project or is not
/// selected.
fn selected<'a>(
  project: &'a Project,
  source: &Document,
  path: &Path,
  line: usize,
) -> Result<&'a Document> {
  let relative = path
    .strip_prefix(&project.root)
    .map_err(|_| invalid(source, line, "Relation target escapes the project"))?;
  let id = relative.to_string_lossy().replace('\\', "/");
  project.document(&id).ok_or_else(|| {
    invalid(
      source,
      line,
      "Relation target is not a selected Markdown source",
    )
  })
}

/// The first sources whose unresolved declarations each have a warning, while those warnings
/// serialize within [`WARNED_BYTES`]; one more counts the rest, so the warnings fit the default
/// `--max-bytes` however many documents a move breaks and however long their paths are.
const WARNED_SOURCES: usize = 10;
const WARNED_BYTES: usize = 4_096;

struct SourceIndex {
  line_count: usize,
  anchors: Option<Result<HashMap<String, Vec<Anchor>>>>,
}

pub(super) struct Resolver<'a> {
  project: &'a Project,
  indexes: HashMap<String, SourceIndex>,
  anchor_count: usize,
  /// The declarations of other sources left unresolved.
  warnings: Vec<Warning>,
  /// The unresolved declarations, and their sources, past [`WARNED_SOURCES`] or [`WARNED_BYTES`].
  omitted: (usize, usize),
}

impl<'a> Resolver<'a> {
  pub(super) fn new(project: &'a Project) -> Self {
    Self {
      project,
      indexes: HashMap::new(),
      anchor_count: 0,
      warnings: Vec::new(),
      omitted: (0, 0),
    }
  }
  /// The range of `document` or of its decoded `anchor`.
  fn reference(&mut self, document: &Document, anchor: Option<&str>) -> Resolution<Reference> {
    let index = self
      .indexes
      .entry(document.id.clone())
      .or_insert_with(|| SourceIndex {
        line_count: raw_line_ranges(&document.text).count(),
        anchors: None,
      });
    let (identifier, line_start, line_end) = match anchor {
      None => (None, 1, index.line_count),
      Some(id) => {
        let count = &mut self.anchor_count;
        let records = index
          .anchors
          .get_or_insert_with(|| {
            let records = anchors(&document.text)?;
            if *count + records.len() > 65536 {
              return Err(HiveXError::new(
                "ANCHOR_LIMIT",
                "A query can retain at most 65536 target anchors; narrow source selection",
              ));
            }
            *count += records.len();
            Ok(by_id(records))
          })
          .as_ref()
          .map_err(Clone::clone)?;
        let found = match named(records, id) {
          Ok(Some(found)) => found,
          Ok(None) => return Ok(Err(invalid(document, 1, "Relation anchor does not exist"))),
          Err(ambiguous) => return Ok(Err(ambiguous)),
        };
        (Some(id.to_owned()), found.line_start, found.line_end)
      }
    };
    Ok(Ok(Reference {
      document: document.id.clone(),
      anchor: identifier,
      version: document.hash.clone(),
      historical: document.historical,
      line_start,
      line_end,
    }))
  }

  pub(super) fn source_reference(
    &mut self,
    source: &Document,
    target: &str,
    line: usize,
  ) -> Result<Reference> {
    let (prefix, fragment) = target
      .split_once('#')
      .map_or((target, None), |(path, fragment)| (path, Some(fragment)));
    let path = prefix.split('?').next().unwrap_or_default();
    let document = if path.is_empty() {
      source
    } else {
      let (target, _) = declared_target(self.project, source, path, line)?;
      selected(self.project, source, &target, line)?
    };
    let anchor = fragment
      .map(|id| percent_decode(id).ok_or_else(|| invalid(document, 1, "Invalid anchor encoding")))
      .transpose()?;
    self.reference(document, anchor.as_deref()).flatten()
  }

  /// Resolve `relation`, whose target [`declared_target`] already validated as `path` and
  /// `anchor`.
  fn resolve(
    &mut self,
    source: &Document,
    relation: DraftRelation,
    (path, anchor): &(PathBuf, Option<String>),
  ) -> Resolution<AuthoredRelation> {
    let line = relation.line_start;
    let target = match selected(self.project, source, path, line) {
      Ok(target) => target,
      Err(missing) => return Ok(Err(missing)),
    };
    let mut from = self.reference(source, None).flatten()?;
    from.line_start = line;
    from.line_end = relation.line_end;
    let declared = |mut error: HiveXError| {
      error.details = Some(json!({
        "document":source.id,"line":line,
        "target":relation.target,"targetDetails":error.details
      }));
      error
    };
    let to = match self
      .reference(target, anchor.as_deref())
      .map_err(declared)?
    {
      Ok(to) => to,
      Err(unresolved) => return Ok(Err(declared(unresolved))),
    };
    Ok(Ok(AuthoredRelation {
      kind: relation.kind,
      literal: relation.kind.literal(),
      from,
      to,
      reason: relation.reason,
    }))
  }

  pub(super) fn relations(
    &mut self,
    id: &str,
    direction: Direction,
  ) -> Result<Vec<AuthoredRelation>> {
    let project = self.project;
    if project.document(id).is_none() {
      return Err(HiveXError::new(
        "SOURCE_NOT_FOUND",
        "Relations require a selected document ID",
      ));
    }
    // Incoming declarations come from ordinary sources; an archived document
    // is scanned only when it is the one queried.
    let sources = project
      .documents
      .iter()
      .filter(|source| source.id == id || (direction != Direction::Outgoing && !source.historical));
    let mut result = self.declarations(sources, Some(id))?;
    result.retain(|relation| {
      direction.includes(relation.from.document == id, relation.to.document == id)
    });
    result.sort_by(|left, right| order(left).cmp(&order(right)));
    Ok(result)
  }

  /// Every declaration of `sources`, resolved; a malformed or duplicate one is an error. A target
  /// that resolves to no section is an error in a declaration of `strict`; another source's
  /// declaration is left out, and a warning per source counts them, so the query continues
  /// with partial coverage (#279).
  fn declarations<'d>(
    &mut self,
    sources: impl Iterator<Item = &'d Document>,
    strict: Option<&str>,
  ) -> Result<Vec<AuthoredRelation>> {
    let mut result = Vec::new();
    let mut count = 0;
    for source in sources {
      let declarations = parse(&source.text).map_err(|error| located(error, source))?;
      let mut seen = HashSet::new();
      let mut unresolved = Vec::new();
      for relation in declarations {
        count += 1;
        if count > MAX_RELATIONS {
          return Err(
            HiveXError::new(
              "RELATION_LIMIT",
              "At most 2048 authored declarations are supported per query",
            )
            .with_details(
              json!({"document":source.id,"line":relation.line_start,"limit":MAX_RELATIONS}),
            ),
          );
        }
        let line = relation.line_start;
        let target = declared_target(self.project, source, &relation.target, line)?;
        let identity = (
          relation.kind.literal(),
          target.clone(),
          relation.reason.clone(),
        );
        if !seen.insert(identity) {
          return Err(invalid(
            source,
            line,
            "Duplicate authored relationship declaration",
          ));
        }
        match self.resolve(source, relation, &target)? {
          Ok(resolved) => result.push(resolved),
          Err(error) => unresolved.push((line, error)),
        }
      }
      self.unresolved(source, unresolved, strict == Some(source.id.as_str()))?;
    }
    Ok(result)
  }

  /// The first of the `unresolved` declarations of `source`, after all of them were validated, as
  /// the error when `strict`; otherwise one warning that counts them, or a count towards the
  /// summary past [`WARNED_SOURCES`] or [`WARNED_BYTES`].
  fn unresolved(
    &mut self,
    source: &Document,
    mut unresolved: Vec<(usize, HiveXError)>,
    strict: bool,
  ) -> Result<()> {
    if unresolved.is_empty() {
      return Ok(());
    }
    let count = unresolved.len();
    let (line, first) = unresolved.swap_remove(0);
    if strict {
      return Err(first);
    }
    let warning = Warning {
      path: source.id.clone(),
      message: format!(
        "Unresolved relations: {count}, the first on line {line} ({}); check --source {} locates each",
        first.message, source.id
      ),
    };
    let bytes: usize = (self.warnings.iter().chain([&warning]))
      .map(|warning| json!(warning).to_string().len())
      .sum();
    if self.omitted.1 > 0 || self.warnings.len() == WARNED_SOURCES || bytes > WARNED_BYTES {
      self.omitted = (self.omitted.0 + count, self.omitted.1 + 1);
      return Ok(());
    }
    self.warnings.push(warning);
    Ok(())
  }

  /// The warnings for the declarations left unresolved, with the summary of those past
  /// [`WARNED_SOURCES`] or [`WARNED_BYTES`]; archived sources need `check --historical`.
  fn into_warnings(mut self) -> Vec<Warning> {
    let (declarations, sources) = self.omitted;
    if sources > 0 {
      self.warnings.push(Warning {
        path: ".".to_owned(),
        message: format!(
          "Unresolved relations: {declarations} in {sources} more sources; check locates each, with --historical in archived sources"
        ),
      });
    }
    self.warnings
  }
}

fn order(relation: &AuthoredRelation) -> (&str, usize, &str, Option<&str>) {
  (
    &relation.from.document,
    relation.from.line_start,
    &relation.to.document,
    relation.to.anchor.as_deref(),
  )
}

/// Attach the declaring document's identity to a parse error.
fn located(mut error: HiveXError, source: &Document) -> HiveXError {
  let details = error.details.get_or_insert_with(|| json!({}));
  details["document"] = json!(source.id);
  details["version"] = json!(source.hash);
  error
}

/// The relationships of document `id`, and the warnings for the declarations of other sources
/// left unresolved.
pub fn relations(
  project: &Project,
  id: &str,
  direction: Direction,
) -> Result<(Vec<AuthoredRelation>, Vec<Warning>)> {
  let mut resolver = Resolver::new(project);
  let relations = resolver.relations(id, direction)?;
  Ok((relations, resolver.into_warnings()))
}

/// The declarations of ordinary sources and of `documents`, resolved in one scan, so each
/// document's outgoing and incoming relationships come from the same coverage `relations` uses,
/// and the warnings for those left unresolved.
pub(super) fn declarations(
  project: &Project,
  documents: &[&str],
) -> Result<(Vec<AuthoredRelation>, Vec<Warning>)> {
  let sources = project
    .documents
    .iter()
    .filter(|source| !source.historical || documents.contains(&source.id.as_str()));
  let mut resolver = Resolver::new(project);
  let declarations = resolver.declarations(sources, None)?;
  Ok((declarations, resolver.into_warnings()))
}
