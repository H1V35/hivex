use super::markdown::is_markdown_path;
use super::markdown::{frontmatter, markdown_options};
use super::{line_content, raw_line_ranges};
use crate::error::{HiveXError, Result};
use icu_properties::props::{Alphabetic, GeneralCategory, GeneralCategoryGroup, JoinControl};
use icu_properties::{CodePointMapData, CodePointSetData};
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::ops::Range;
use url::Url;

pub const MAX_RELATIONS: usize = 2_048;
const MAX_ANCHORS: usize = 32_768;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RelationKind {
  DependsOn,
  ExceptionTo,
  Supersedes,
  Implements,
  Extends,
}

impl RelationKind {
  pub const ALL: [Self; 5] = [
    Self::DependsOn,
    Self::ExceptionTo,
    Self::Supersedes,
    Self::Implements,
    Self::Extends,
  ];

  pub const fn literal(self) -> &'static str {
    match self {
      Self::DependsOn => "Depends on",
      Self::ExceptionTo => "Exception to",
      Self::Supersedes => "Supersedes",
      Self::Implements => "Implements",
      Self::Extends => "Extends",
    }
  }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftRelation {
  pub kind: RelationKind,
  pub target: String,
  pub reason: String,
  pub line_start: usize,
  pub line_end: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Anchor {
  pub id: String,
  pub line_start: usize,
  pub line_end: usize,
}

#[derive(Clone, Debug)]
struct Heading {
  end: usize,
  level: u8,
  start: usize,
  text: String,
}

/// What GitHub derives a heading's ID from, for every heading, quoted or in a list too.
#[derive(Default)]
struct HeadingId {
  text: String,
  /// Whether the heading has inline content; GitHub generates no ID for one without it.
  content: bool,
  /// Whether the heading is one of `MarkdownScan::headings`.
  target: bool,
}

#[derive(Clone, Debug)]
struct ExplicitAnchor {
  id: String,
  offset: usize,
}

#[derive(Default)]
struct MarkdownScan {
  body_offset: usize,
  blockquote_depth: usize,
  list_depth: usize,
  image_depth: usize,
  heading: Option<Heading>,
  headings: Vec<Heading>,
  heading_id: Option<HeadingId>,
  /// Every heading in document order.
  heading_ids: Vec<HeadingId>,
  explicit_anchors: Vec<ExplicitAnchor>,
  ignored_html_until: Option<&'static str>,
  anchor_limit: bool,
}

impl MarkdownScan {
  fn anchor_slot(&mut self) -> bool {
    if self.headings.len() + self.explicit_anchors.len() < MAX_ANCHORS {
      return true;
    }
    self.anchor_limit = true;
    false
  }

  /// Every heading has an ID source; only a root heading is a target.
  fn start_heading(&mut self, level: HeadingLevel, range: Range<usize>) {
    self.heading_id = Some(HeadingId::default());
    if self.blockquote_depth == 0 && self.list_depth == 0 {
      self.heading = Some(Heading {
        end: self.body_offset + range.end,
        level: heading_level(level),
        start: self.body_offset + range.start,
        text: String::new(),
      });
    }
  }

  fn end_heading(&mut self) {
    let mut id = self.heading_id.take().unwrap_or_default();
    let heading = self.heading.take();
    id.target = heading.is_some();
    if id.target && !self.anchor_slot() {
      return;
    }
    self.heading_ids.push(id);
    self.headings.extend(heading);
  }

  /// Any rendered inline element is content, an image, `<br>` or an empty link too; an
  /// HTML comment or closing tag is not. It reads each parser event before HTML is joined.
  fn mark_heading_content(&mut self, event: &Event<'_>) {
    let rendered = match event {
      Event::End(TagEnd::Heading(_)) => false,
      Event::Html(html) | Event::InlineHtml(html) => {
        !(html.starts_with("<!--") || html.starts_with("</"))
      }
      _ => true,
    };
    if rendered && let Some(id) = &mut self.heading_id {
      id.content = true;
    }
  }

  fn push_heading_text(&mut self, text: &str) {
    if let Some(heading) = &mut self.heading {
      heading.text.push_str(text);
    }
    // GitHub's ID leaves out an image's description.
    if self.image_depth == 0
      && let Some(id) = &mut self.heading_id
    {
      id.text.push_str(text);
    }
  }

  fn accept(&mut self, event: Event<'_>, range: Range<usize>) {
    match event {
      Event::Start(Tag::BlockQuote(_)) => self.blockquote_depth += 1,
      Event::End(TagEnd::BlockQuote(_)) => {
        self.blockquote_depth = self.blockquote_depth.saturating_sub(1);
      }
      Event::Start(Tag::List(_)) => self.list_depth += 1,
      Event::End(TagEnd::List(_)) => self.list_depth = self.list_depth.saturating_sub(1),
      Event::Start(Tag::Image { .. }) => self.image_depth += 1,
      Event::End(TagEnd::Image) => self.image_depth = self.image_depth.saturating_sub(1),
      Event::Start(Tag::Heading { level, .. }) => self.start_heading(level, range),
      Event::End(TagEnd::Heading(_)) => self.end_heading(),
      Event::Text(text) | Event::Code(text) => self.push_heading_text(&text),
      Event::SoftBreak | Event::HardBreak => {
        if let Some(heading) = &mut self.heading {
          heading.text.push(' ');
        }
      }
      Event::Html(html) | Event::InlineHtml(html) if self.blockquote_depth == 0 => {
        for (id, offset) in explicit_ids(&html, &mut self.ignored_html_until) {
          if !self.anchor_slot() {
            return;
          }
          self.explicit_anchors.push(ExplicitAnchor {
            id,
            offset: self.body_offset + range.start + offset,
          });
        }
      }
      _ => {}
    }
  }
}

fn heading_level(level: HeadingLevel) -> u8 {
  match level {
    HeadingLevel::H1 => 1,
    HeadingLevel::H2 => 2,
    HeadingLevel::H3 => 3,
    HeadingLevel::H4 => 4,
    HeadingLevel::H5 => 5,
    HeadingLevel::H6 => 6,
  }
}

fn explicit_ids(html: &str, ignored_until: &mut Option<&'static str>) -> Vec<(String, usize)> {
  const PREFIX: &str = "<a id=\"";
  const SUFFIX: &str = "\">";
  let lower = html.to_ascii_lowercase();
  let mut cursor = 0;
  let mut result = Vec::new();
  while cursor < html.len() && result.len() <= MAX_ANCHORS {
    if let Some(ending) = *ignored_until {
      let Some(end) = ignored_html_end(&lower[cursor..], ending) else {
        break;
      };
      cursor += end;
      *ignored_until = None;
      continue;
    }
    let Some(start) = html[cursor..].find('<') else {
      break;
    };
    let start = cursor + start;
    if lower[start..].starts_with("<!--") {
      *ignored_until = Some("-->");
      cursor = start + 4;
      continue;
    }
    let Some(end) = html_tag_end(&html[start..]) else {
      break;
    };
    cursor = start + end + 1;
    let tag = &lower[start..cursor];
    if let Some(ending) = raw_text_ending(tag) {
      *ignored_until = Some(ending);
      continue;
    }
    let Some(id) = html[start..cursor]
      .strip_prefix(PREFIX)
      .and_then(|tag| tag.strip_suffix(SUFFIX))
    else {
      continue;
    };
    if !id.is_empty()
      && !id
        .chars()
        .any(|value| value.is_whitespace() || ['"', '<', '>', '&'].contains(&value))
    {
      result.push((id.to_owned(), start));
    }
  }
  result
}

fn ignored_html_end(html: &str, ending: &str) -> Option<usize> {
  if ending == "\0" {
    return None;
  }
  html.match_indices(ending).find_map(|(index, _)| {
    let boundary = html[index + ending.len()..].chars().next();
    if ending == "-->" {
      return Some(index + ending.len());
    }
    if !boundary.is_some_and(|value| value.is_whitespace() || ['>', '/'].contains(&value)) {
      return None;
    }
    html_tag_end(&html[index..]).map(|end| index + end + 1)
  })
}

fn html_tag_end(tag: &str) -> Option<usize> {
  let mut quote = None;
  for (index, character) in tag.char_indices() {
    match (quote, character) {
      (Some(expected), actual) if expected == actual => quote = None,
      (None, '\'' | '"') => quote = Some(character),
      (None, '>') => return Some(index),
      _ => {}
    }
  }
  None
}

fn raw_text_ending(tag: &str) -> Option<&'static str> {
  [
    ("script", "</script"),
    ("style", "</style"),
    ("textarea", "</textarea"),
    ("title", "</title"),
    ("xmp", "</xmp"),
    ("iframe", "</iframe"),
    ("noembed", "</noembed"),
    ("noframes", "</noframes"),
    ("plaintext", "\0"),
  ]
  .into_iter()
  .find_map(|(name, ending)| {
    tag
      .strip_prefix('<')
      .and_then(|tag| tag.strip_prefix(name))
      .filter(|suffix| suffix.starts_with('>') || suffix.starts_with(char::is_whitespace))
      .map(|_| ending)
  })
}

fn scan_markdown(text: &str) -> Result<MarkdownScan> {
  let body = frontmatter(text).map_or(text, |front| front.body);
  let body_offset = text.len() - body.len();
  let mut scan = MarkdownScan {
    body_offset,
    ..MarkdownScan::default()
  };
  let mut events = Parser::new_ext(body, markdown_options())
    .into_offset_iter()
    .peekable();
  while let Some((event, mut range)) = events.next() {
    scan.mark_heading_content(&event);
    if matches!(event, Event::Html(_) | Event::InlineHtml(_)) {
      while events.peek().is_some_and(|(next, next_range)| {
        matches!(next, Event::Html(_) | Event::InlineHtml(_))
          && next_range.start >= range.end
          && body[range.end..next_range.start].trim().is_empty()
      }) {
        let (next, next_range) = events.next().expect("peeked event");
        scan.mark_heading_content(&next);
        range.end = next_range.end;
      }
      scan.accept(Event::Html(body[range.clone()].into()), range);
    } else {
      scan.accept(event, range);
    }
    if scan.anchor_limit {
      return Err(HiveXError::new(
        "ANCHOR_LIMIT",
        "At most 32768 headings and explicit anchors are supported per document",
      ));
    }
  }
  Ok(scan)
}

pub(super) struct Section {
  pub line_start: usize,
  pub line_end: usize,
  pub bytes: Range<usize>,
  pub context_end: usize,
}

/// Split a document into a preamble and one section per root heading.
///
/// A section's bytes run to the next heading of any level, while its lines
/// extend through its subsections; `context_end` is the byte end of that last
/// line. Only the needed line boundaries are retained, never every line.
pub(super) fn sections(text: &str) -> Result<Vec<Section>> {
  let scan = scan_markdown(text)?;
  let (positions, line_count) = line_positions(text, &scan);
  let heading_lines: Vec<_> = scan
    .headings
    .iter()
    .map(|heading| positions[&heading.start])
    .collect();
  let starts: Vec<_> = std::iter::once(1)
    .chain(heading_lines.iter().copied())
    .collect();
  let preamble_end = heading_lines.first().map_or(line_count, |line| line - 1);
  let ends: Vec<_> = std::iter::once(preamble_end)
    .chain(
      (0..scan.headings.len())
        .map(|index| section_end(&scan.headings, index, &positions, line_count)),
    )
    .collect();
  let bounds = line_bounds(text, &starts.iter().chain(&ends).copied().collect());
  let mut sections = Vec::new();
  for (index, (&line_start, &line_end)) in starts.iter().zip(&ends).enumerate() {
    let first_byte = bounds[&line_start].start;
    let next = starts.get(index + 1);
    let next_byte = next.map_or(text.len(), |line| bounds[line].start);
    // An empty preamble before a first-line heading is not a section.
    if first_byte < next_byte || next.is_none() {
      sections.push(Section {
        line_start,
        line_end,
        bytes: first_byte..next_byte,
        context_end: bounds[&line_end].end,
      });
    }
  }
  Ok(sections)
}

/// The texts of the headings whose sections enclose one-based `line`, outermost first, and the
/// lines of the innermost one through its subsections, or of the preamble before any heading.
pub(super) fn enclosing(text: &str, line: usize) -> Result<(Vec<String>, (usize, usize))> {
  let scan = scan_markdown(text)?;
  let (positions, line_count) = line_positions(text, &scan);
  let mut path: Vec<usize> = Vec::new();
  for (index, heading) in scan.headings.iter().enumerate() {
    if positions[&heading.start] > line {
      break;
    }
    path.retain(|outer| scan.headings[*outer].level < heading.level);
    path.push(index);
  }
  let lines = path.last().map_or_else(
    || {
      let first = scan.headings.first();
      (
        1,
        first.map_or(line_count, |heading| positions[&heading.start] - 1),
      )
    },
    |&index| {
      let start = positions[&scan.headings[index].start];
      (
        start,
        section_end(&scan.headings, index, &positions, line_count),
      )
    },
  );
  let headings = path
    .into_iter()
    .map(|index| scan.headings[index].text.trim().to_owned())
    .collect();
  Ok((headings, lines))
}

/// Byte ranges, with line endings, of the requested one-based lines.
fn line_bounds(text: &str, lines: &HashSet<usize>) -> HashMap<usize, Range<usize>> {
  raw_line_ranges(text)
    .enumerate()
    .map(|(index, range)| (index + 1, range))
    .filter(|(line, _)| lines.contains(line))
    .collect()
}

fn line_positions(text: &str, scan: &MarkdownScan) -> (BTreeMap<usize, usize>, usize) {
  let offsets: BTreeSet<_> = scan
    .headings
    .iter()
    .flat_map(|heading| [heading.start, heading.end])
    .chain(scan.explicit_anchors.iter().map(|anchor| anchor.offset))
    .collect();
  let mut offsets = offsets.into_iter().peekable();
  let mut positions = BTreeMap::new();
  let mut count = 0;
  for (line, range) in raw_line_ranges(text).enumerate() {
    count = line + 1;
    while offsets.peek().is_some_and(|offset| *offset < range.end) {
      positions.insert(offsets.next().expect("peeked offset"), count);
    }
  }
  for offset in offsets {
    positions.insert(offset, count);
  }
  (positions, count)
}

fn relation_error(line: usize, cause: &'static str) -> HiveXError {
  HiveXError::new(
    "INVALID_RELATION",
    "Invalid entry in the Relationships section",
  )
  .with_details(json!({"line": line, "cause": cause}))
}

fn kind_prefix(value: &str) -> Option<(RelationKind, &str)> {
  RelationKind::ALL.into_iter().find_map(|kind| {
    value
      .strip_prefix(kind.literal())
      .and_then(|rest| rest.strip_prefix(' '))
      .map(|rest| (kind, rest))
  })
}

fn parsed_link_target(line: &str, line_number: usize) -> Result<String> {
  let mut list_count = 0;
  let mut item_count = 0;
  let mut targets = Vec::new();
  let mut invalid = false;
  for event in Parser::new_ext(line, markdown_options()) {
    match event {
      Event::Start(Tag::List(None)) => list_count += 1,
      Event::Start(Tag::Item) => item_count += 1,
      Event::Start(Tag::Link {
        dest_url, title, ..
      }) => {
        if !title.is_empty() {
          invalid = true;
        }
        targets.push(dest_url.into_string());
      }
      Event::Text(_) | Event::End(TagEnd::List(_) | TagEnd::Item | TagEnd::Link) => {}
      _ => invalid = true,
    }
  }
  if invalid || list_count != 1 || item_count != 1 || targets.len() != 1 {
    return Err(relation_error(
      line_number,
      "entry must be one unordered list item with exactly one plain inline link",
    ));
  }
  Ok(targets.remove(0))
}

fn valid_target(target: &str) -> bool {
  let (path, anchor) = target
    .split_once('#')
    .map_or((target, None), |(path, anchor)| (path, Some(anchor)));
  (!path.is_empty() || anchor.is_some())
    && anchor.is_none_or(|id| !id.is_empty() && !id.contains('#'))
    && !path.contains('?')
    && !path.starts_with('/')
    && !path.starts_with('\\')
    && !path.contains('\\')
    && !target.chars().any(char::is_whitespace)
    && (path.is_empty() || is_markdown_path(path))
    && Url::parse(target).is_err()
}

fn parse_relation_line(line: &str, line_number: usize) -> Result<DraftRelation> {
  let entry = line
    .strip_prefix("- ")
    .ok_or_else(|| relation_error(line_number, "expected one unindented unordered bullet line"))?;
  let (kind, declaration) = kind_prefix(entry)
    .ok_or_else(|| relation_error(line_number, "unknown or malformed relationship literal"))?;
  let Some(declaration) = declaration.strip_prefix('[') else {
    return Err(relation_error(
      line_number,
      "expected a plain Markdown link after the literal",
    ));
  };
  let Some((label, remainder)) = declaration.split_once("](") else {
    return Err(relation_error(line_number, "malformed Markdown link"));
  };
  if label.is_empty() || label.contains('[') || label.contains(']') {
    return Err(relation_error(
      line_number,
      "link label must be non-empty plain text",
    ));
  }
  let Some((raw_target, suffix)) = remainder.split_once(')') else {
    return Err(relation_error(
      line_number,
      "malformed Markdown link destination",
    ));
  };
  let Some(reason) = suffix.strip_prefix(": ") else {
    return Err(relation_error(
      line_number,
      "expected ': ' followed by a reason",
    ));
  };
  if reason.trim().is_empty() {
    return Err(relation_error(
      line_number,
      "relationship reason must be non-empty",
    ));
  }
  let target = parsed_link_target(line, line_number)?;
  if target != raw_target {
    return Err(relation_error(
      line_number,
      "entry must contain only its one parsed link",
    ));
  }
  if !valid_target(&target) {
    return Err(relation_error(
      line_number,
      "target must be a relative Markdown source with an optional non-empty fragment",
    ));
  }
  Ok(DraftRelation {
    kind,
    target,
    reason: reason.to_owned(),
    line_start: line_number,
    line_end: line_number,
  })
}

/// Parse one optional level-two Relationships section.
///
/// Every nonblank line in the section must be a formal relation entry; errors
/// identify its one-based source line and cause instead of dropping it.
pub fn parse(text: &str) -> Result<Vec<DraftRelation>> {
  let scan = scan_markdown(text)?;
  let mut blocks = scan
    .headings
    .iter()
    .enumerate()
    .filter(|(_, heading)| heading.level == 2 && heading.text.trim() == "Relationships");
  let Some((index, heading)) = blocks.next() else {
    return Ok(Vec::new());
  };
  let duplicate = blocks.next().map(|(_, duplicate)| duplicate.start);
  let block = heading.end
    ..scan
      .headings
      .iter()
      .skip(index + 1)
      .find(|next| next.level <= 2)
      .map_or(text.len(), |next| next.start);
  let mut relations = Vec::new();
  for (index, range) in raw_line_ranges(text).enumerate() {
    let line_number = index + 1;
    let line = line_content(&text[range.clone()]);
    if range.contains(&heading.start) && line != "## Relationships" {
      return Err(relation_error(
        line_number,
        "expected exact '## Relationships' heading",
      ));
    }
    if duplicate.is_some_and(|start| range.contains(&start)) {
      return Err(relation_error(
        line_number,
        "document has more than one H2 Relationships section",
      ));
    }
    if !block.contains(&range.start) || line.trim().is_empty() {
      continue;
    }
    if relations.len() == MAX_RELATIONS {
      return Err(
        HiveXError::new(
          "RELATION_LIMIT",
          "At most 2048 authored declarations are supported per query",
        )
        .with_details(json!({"line": line_number, "limit": MAX_RELATIONS})),
      );
    }
    relations.push(parse_relation_line(line, line_number)?);
  }
  Ok(relations)
}

/// GitHub's heading ID: lowercase each character, keep only Unicode word characters,
/// hyphens and spaces, then turn each space into a hyphen.
fn github_slug(text: &str) -> String {
  // Per character, as GitHub does: a final `Σ` becomes `σ`, not `ς`.
  text
    .chars()
    .flat_map(char::to_lowercase)
    .filter_map(|character| match character {
      ' ' => Some('-'),
      _ if character == '-' || is_word(character) => Some(character),
      _ => None,
    })
    .collect()
}

/// A Unicode word character: alphabetic, a mark, a decimal digit, connector punctuation
/// or a join control.
fn is_word(character: char) -> bool {
  let category = CodePointMapData::<GeneralCategory>::new().get(character);
  CodePointSetData::new::<Alphabetic>().contains(character)
    || GeneralCategoryGroup::Mark.contains(category)
    || matches!(
      category,
      GeneralCategory::DecimalNumber | GeneralCategory::ConnectorPunctuation
    )
    || CodePointSetData::new::<JoinControl>().contains(character)
}

/// GitHub's ID for each of `scan.headings`, empty when it has none. GitHub generates the
/// IDs in document order for every heading with content, quoted and list headings
/// included, then gives each heading, one without content too, the next ID generated for
/// its slug while one remains: `##`, `## 🎉` and `## 😀` get an empty ID, `-1` and none.
fn heading_ids(scan: &MarkdownScan) -> Vec<String> {
  let slugs: Vec<String> = scan
    .heading_ids
    .iter()
    .map(|heading| github_slug(&heading.text))
    .collect();
  let mut counts = HashMap::new();
  let mut used = HashSet::new();
  let mut generated: HashMap<&str, VecDeque<String>> = HashMap::new();
  for (slug, heading) in slugs.iter().zip(&scan.heading_ids) {
    if heading.content {
      let id = unique_heading_slug(slug, &mut counts, &mut used);
      generated.entry(slug).or_default().push_back(id);
    }
  }
  slugs
    .iter()
    .zip(&scan.heading_ids)
    .filter_map(|(slug, heading)| {
      let id = generated
        .get_mut(slug.as_str())
        .and_then(VecDeque::pop_front)
        .unwrap_or_default();
      heading.target.then_some(id)
    })
    .collect()
}

fn unique_heading_slug(
  base: &str,
  counts: &mut HashMap<String, usize>,
  used: &mut HashSet<String>,
) -> String {
  let count = counts.entry(base.to_owned()).or_default();
  loop {
    let candidate = if *count == 0 {
      base.to_owned()
    } else {
      format!("{base}-{}", *count)
    };
    *count += 1;
    if used.insert(candidate.clone()) {
      return candidate;
    }
  }
}

fn section_end(
  headings: &[Heading],
  index: usize,
  starts: &BTreeMap<usize, usize>,
  line_count: usize,
) -> usize {
  let heading = &headings[index];
  headings
    .iter()
    .skip(index + 1)
    .find(|next| next.level <= heading.level)
    .map_or(line_count, |next| starts[&next.start].saturating_sub(1))
}

/// The heading whose section an explicit anchor at `offset` takes: the one whose text contains
/// its marker, otherwise the nearest following one, or the last one when none follows. A
/// heading's range ends where the next line starts, so a marker on that line already follows
/// the heading.
fn explicit_section(headings: &[Heading], offset: usize) -> Option<usize> {
  headings
    .iter()
    .position(|heading| offset < heading.end)
    .or(headings.len().checked_sub(1))
}

pub fn ambiguous_anchor(id: &str, first_line: usize, line: usize) -> HiveXError {
  HiveXError::new("AMBIGUOUS_ANCHOR", "Document contains a duplicate anchor").with_details(json!({
    "anchor": id,
    "cause": "the same anchor ID names more than one target section",
    "firstLine": first_line,
    "line": line,
  }))
}

/// Return root heading slugs and explicit empty `<a id="…"></a>` anchors in document order, a
/// repeated ID included; [`by_id`] indexes them for [`named`] and [`duplicates`] lists the
/// repetitions.
///
/// Heading ranges include the heading through the next same-or-higher heading.
/// An explicit ID starts at its marker and ends with the section [`explicit_section`] selects.
/// A marker that repeats the ID of that section's heading is one anchor with it, starting at
/// whichever of the two comes first.
pub fn anchors(text: &str) -> Result<Vec<Anchor>> {
  let scan = scan_markdown(text)?;
  if scan.headings.is_empty() && scan.explicit_anchors.is_empty() {
    return Ok(Vec::new());
  }
  let (starts, line_count) = line_positions(text, &scan);
  let ids = heading_ids(&scan);
  let end = |section: Option<usize>| {
    section.map_or(line_count, |index| {
      section_end(&scan.headings, index, &starts, line_count)
    })
  };
  let mut anchors = Vec::new();
  let mut marked = HashSet::new();
  for marker in &scan.explicit_anchors {
    let section = explicit_section(&scan.headings, marker.offset);
    let mut line_start = starts[&marker.offset];
    // The same ID leading to the same section is not ambiguous (#279).
    if let Some(index) = section.filter(|index| ids[*index] == marker.id) {
      marked.insert(index);
      line_start = line_start.min(starts[&scan.headings[index].start]);
    }
    anchors.push(Anchor {
      id: marker.id.clone(),
      line_start,
      line_end: end(section),
    });
  }
  for ((index, heading), id) in scan.headings.iter().enumerate().zip(ids) {
    if !id.is_empty() && !marked.contains(&index) {
      anchors.push(Anchor {
        id,
        line_start: starts[&heading.start],
        line_end: end(Some(index)),
      });
    }
  }
  anchors.sort_by_key(|anchor| (anchor.line_start, anchor.line_end));
  Ok(anchors)
}

/// A document's anchors by ID, each in document order, so a lookup does not scan them all.
pub fn by_id(anchors: Vec<Anchor>) -> HashMap<String, Vec<Anchor>> {
  let mut indexed: HashMap<String, Vec<Anchor>> = HashMap::new();
  for anchor in anchors {
    indexed.entry(anchor.id.clone()).or_default().push(anchor);
  }
  indexed
}

/// The anchor `id` names in a document's [`by_id`] index, if any; an `AMBIGUOUS_ANCHOR` error
/// when it names more than one section. A repeated ID affects only the links to it (#279).
pub fn named<'a>(
  anchors: &'a HashMap<String, Vec<Anchor>>,
  id: &str,
) -> Result<Option<&'a Anchor>> {
  match anchors.get(id).map(Vec::as_slice) {
    Some([first, other, ..]) => Err(ambiguous_anchor(id, first.line_start, other.line_start)),
    found => Ok(found.and_then(<[Anchor]>::first)),
  }
}

/// Each anchor whose ID an earlier anchor of the document already takes, with that first line.
pub fn duplicates(anchors: &[Anchor]) -> Vec<(usize, &Anchor)> {
  let mut first = HashMap::new();
  anchors
    .iter()
    .enumerate()
    .filter_map(|(index, anchor)| {
      let earlier = *first.entry(anchor.id.as_str()).or_insert(index);
      (earlier != index).then(|| (anchors[earlier].line_start, anchor))
    })
    .collect()
}

#[cfg(test)]
mod tests {
  use super::{Anchor, RelationKind, anchors, by_id, duplicates, named, parse};

  #[test]
  fn parses_only_the_root_relationships_block_with_original_lines() {
    let source = "---\r\ntitle: demo\r\n---\r\n> ## Relationships\r\n> - Requires [ignored](ignored.md#x): quote\r\n\r\n## Relationships\r\n\r\n- Depends on [Foundation](foundation.md#scope): required first\r\n- Exception to [Foundation](foundation.md#scope): narrow case\r\n\r\n## Notes\r\nfree prose\r\n";
    let parsed = parse(source).expect("valid relations");
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0].kind, RelationKind::DependsOn);
    assert_eq!(parsed[0].target, "foundation.md#scope");
    assert_eq!(parsed[0].reason, "required first");
    assert_eq!((parsed[0].line_start, parsed[0].line_end), (9, 9));
    assert_eq!(parsed[1].kind, RelationKind::ExceptionTo);
    assert_eq!((parsed[1].line_start, parsed[1].line_end), (10, 10));
  }

  #[test]
  fn reports_unknown_malformed_and_multiple_relationship_blocks() {
    let error = parse("## Relationships\n- Requires [X](x.md#y): reason\n")
      .expect_err("unknown relation literal must not disappear");
    assert_eq!(error.code, "INVALID_RELATION");
    assert_eq!(error.details.unwrap()["line"], 2);

    let error = parse("## Relationships\n- Depends on **[X](x.md#y)**: reason\n")
      .expect_err("formatted entries are outside the grammar");
    assert_eq!(error.code, "INVALID_RELATION");

    let error = parse("## Relationships\n- Depends on [X](x.md#y): reason\n## Relationships\n")
      .expect_err("only one formal block is allowed");
    assert_eq!(error.details.unwrap()["line"], 3);
  }

  #[test]
  fn ignores_relationship_text_in_code_and_quoted_blocks() {
    let source =
      "```md\n## Relationships\nnot an entry\n```\n> ## Relationships\n> prose\n## Other\nprose\n";
    assert_eq!(
      parse(source)
        .expect("outside text is ordinary Markdown")
        .len(),
      0
    );
  }

  #[test]
  fn rejects_multiple_links_and_non_markdown_targets() {
    for entry in [
      "- Depends on [X](x.md#y): see [also](z.md#q)",
      "- Depends on [X](https://example.test/x.md#y): reason",
      "- Depends on [X](x.md#): reason",
    ] {
      let source = format!("## Relationships\n{entry}\n");
      assert_eq!(
        parse(&source).expect_err("invalid target").code,
        "INVALID_RELATION"
      );
    }
  }

  #[test]
  fn gives_duplicate_headings_github_style_suffixes_and_rejects_duplicate_ids() {
    let values = anchors("# A title\n## A title\n## A title\n").expect("unique heading IDs");
    assert_eq!(
      values
        .iter()
        .map(|value| value.id.as_str())
        .collect::<Vec<_>>(),
      vec!["a-title", "a-title-1", "a-title-2"]
    );
    assert!(
      values
        .iter()
        .all(|value: &Anchor| value.line_end >= value.line_start)
    );

    // A marker that repeats the ID of the heading whose section it takes, before it, in its text
    // or after the last heading, names that section from whichever of the two comes first.
    for source in [
      "<a id=\"same\"></a>\n## Same\n",
      "## <a id=\"same\"></a>Same\ntext\n",
      "## Same\n<a id=\"same\"></a>\n",
    ] {
      let values = by_id(anchors(source).expect("one anchor for the section"));
      let found = named(&values, "same")
        .expect("not ambiguous")
        .expect("named");
      assert_eq!((found.line_start, found.line_end), (1, 2), "{source}");
    }
    // An ID leading to different sections is ambiguous: a marker after its heading that takes the
    // next section, two markers, a marker with another heading's ID.
    for source in [
      "## Same\n<a id=\"same\"></a>\n## Next\n",
      "<a id=\"same\"></a>\n<a id=\"same\"></a>\n## Same\n",
      "<a id=\"other\"></a>\n## Same\n## Other\n",
    ] {
      let values = anchors(source).expect("a repeated ID does not fail the document");
      let id = values[0].id.clone();
      let error = named(&by_id(values.clone()), &id).expect_err("the ID names two sections");
      assert_eq!(error.code, "AMBIGUOUS_ANCHOR", "{source}");
      assert_eq!(duplicates(&values).len(), 1, "{source}");
    }
  }

  /// Expected IDs are the ones GitHub rendered for this document on 2026-12-01.
  #[test]
  fn heading_ids_match_github_for_unicode_punctuation_and_symbols() {
    let source = "# Decision — never in a hook\n## A → B «quoted»\n## 🎉 Emoji party\n## Canción de Ñandú ÁÉÍ\n## UPPER Case\n## two  spaces\n## snake_case_name\n## ΟΔΟΣ ΣΑΣ\n## family 👨\u{200d}👩\u{200d}👧 zwj\n## tab\there and nbsp\u{a0}here\nSetext first\nsecond line\n---\n## Tai Yo \u{1e6c0}\n## Tolong Siki — \u{11de1}\n## Beria Erfe \u{16ea0}\n## \u{1f170}\u{fe0f} letter emoji\n## Gear ⚙\u{fe0f} — Reference\n## ![alt](example.png) Title — Reference\n## Before&#10;After\n## Repeat\n## Repeat\n## Repeat-1\n## Repeat\n## 🎉\n## 🎉\n";
    let values = anchors(source).expect("unique heading IDs");
    assert_eq!(
      values
        .iter()
        .map(|value| value.id.as_str())
        .collect::<Vec<_>>(),
      vec![
        "decision--never-in-a-hook",
        "a--b-quoted",
        "-emoji-party",
        "canción-de-ñandú-áéí",
        "upper-case",
        "two--spaces",
        "snake_case_name",
        "οδοσ-σασ",
        "family-\u{200d}\u{200d}-zwj",
        "tabhere-and-nbsphere",
        "setext-firstsecond-line",
        "tai-yo-\u{1e6c0}",
        "tolong-siki--\u{11de1}",
        "beria-erfe-\u{16ebb}",
        "\u{1f170}\u{fe0f}-letter-emoji",
        "gear-\u{fe0f}--reference",
        "-title--reference",
        "beforeafter",
        "repeat",
        "repeat-1",
        "repeat-1-1",
        "repeat-2",
        "-1",
      ]
    );
  }

  /// GitHub rendered this document on 2026-12-01 with `a--b-2` on line 5 and `-1` on line 11.
  #[test]
  fn quoted_and_list_headings_take_ids_and_headings_without_text_do_not() {
    let source = "> ## A — B\n\n- ## A — B\n\n## A — B\n\n##\n\n## 🎉\n\n## -1\n";
    let values = anchors(source).expect("unique heading IDs");
    assert_eq!(
      values
        .iter()
        .map(|value| (value.id.as_str(), value.line_start))
        .collect::<Vec<_>>(),
      vec![("a--b-2", 5), ("-1", 11)]
    );
  }

  #[test]
  fn quoted_headings_do_not_count_towards_the_anchor_limit() {
    let source = format!("{}\n## Root\n", "> # Quoted\n".repeat(super::MAX_ANCHORS));
    let values = anchors(&source).expect("quoted headings are not anchor records");
    assert_eq!(
      values
        .iter()
        .map(|value| value.id.as_str())
        .collect::<Vec<_>>(),
      vec!["root"]
    );
  }

  /// GitHub rendered these documents on 2026-12-01 with these IDs and lines.
  #[test]
  fn headings_with_an_empty_id_get_github_suffixes_in_order() {
    let cases = [
      ("##\n\n## 🎉\n\n## 😀\n", vec![("-1", 3)]),
      ("## <!-- c -->\n\n## 🎉\n\n## 😀\n", vec![("-1", 3)]),
      ("## ![alt](x.png)\n\n## 🎉\n", vec![("-1", 3)]),
      ("## <br>\n\n## 🎉\n\n## 😀\n", vec![("-1", 3), ("-2", 5)]),
      ("## [](x)\n\n## 🎉\n\n## 😀\n", vec![("-1", 3), ("-2", 5)]),
      (
        "## <!-- c --><br>\n\n## 🎉\n\n## 😀\n",
        vec![("-1", 3), ("-2", 5)],
      ),
      ("## </span>\n\n## 🎉\n\n## 😀\n", vec![("-1", 3)]),
    ];
    for (source, expected) in cases {
      let values = anchors(source).expect("unique heading IDs");
      assert_eq!(
        values
          .iter()
          .map(|value| (value.id.as_str(), value.line_start))
          .collect::<Vec<_>>(),
        expected,
        "{source}"
      );
    }
  }

  #[test]
  fn ignores_frontmatter_fences_code_and_quoted_anchors() {
    let source = "---\ntitle: demo\n---\n> ## Quoted\n> <a id=\"quoted\"></a>\n```md\n# Code\n<a id=\"code\"></a>\n```\n## Real\n<a id=\"manual\"></a>\n";
    let values = anchors(source).expect("unambiguous anchors");
    assert_eq!(
      values
        .iter()
        .map(|value| value.id.as_str())
        .collect::<Vec<_>>(),
      vec!["real", "manual"]
    );
    assert_eq!((values[0].line_start, values[0].line_end), (10, 11));
    assert_eq!((values[1].line_start, values[1].line_end), (11, 11));
  }

  #[test]
  fn explicit_anchors_take_the_section_of_the_following_or_last_heading() {
    let source = "<a id=\"intro\"></a>\n# Title\ntext\n\n<a id=\"before-next\"></a>\n# Next\nmore\n<a id=\"tail\"></a>\n";
    let ranges: Vec<_> = anchors(source)
      .expect("unambiguous anchors")
      .into_iter()
      .map(|anchor| (anchor.id, anchor.line_start, anchor.line_end))
      .collect();
    let expected = [
      ("intro", 1, 5),
      ("title", 2, 5),
      ("before-next", 5, 8),
      ("next", 6, 8),
      ("tail", 8, 8),
    ];
    assert_eq!(
      ranges,
      expected.map(|(id, start, end)| (id.to_owned(), start, end))
    );
  }

  #[test]
  fn an_anchor_under_a_heading_takes_the_following_section_unless_inside_its_text() {
    let source = "# Guide\n\n## Child <a id=\"inline\"></a>\n<a id=\"right-after\"></a>\ntext\n\n<a id=\"after-text\"></a>\nmore\n\n## Next\nend\n";
    let ranges: Vec<_> = anchors(source)
      .expect("unambiguous anchors")
      .into_iter()
      .filter(|anchor| ["right-after", "after-text", "inline"].contains(&anchor.id.as_str()))
      .map(|anchor| (anchor.id, anchor.line_start, anchor.line_end))
      .collect();
    let expected = [
      ("inline", 3, 9),
      ("right-after", 4, 11),
      ("after-text", 7, 11),
    ];
    assert_eq!(
      ranges,
      expected.map(|(id, start, end)| (id.to_owned(), start, end))
    );
  }
}
