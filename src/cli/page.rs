//! Byte-bounded result pages and the continuations that resume them.
use super::arguments::Arguments;
use crate::documents::{Unresolved, Warning};
use crate::error::{HiveXError, Result};
use serde_json::Value;
use std::cell::RefCell;
use std::path::Path;

const DEFAULT_MAX_BYTES: usize = 16_384;
const MAX_BYTES: usize = 65_536;

thread_local! {
  /// The version warning `max_bytes` made room for; `cli::run` adds it to the response.
  static VERSION_WARNING: RefCell<Option<Value>> = const { RefCell::new(None) };
}

/// `--max-bytes`, the bound of a complete serialized response, less the room a version warning
/// for the selected root needs.
pub fn max_bytes(arguments: &Arguments) -> Result<usize> {
  let max_bytes = text_bytes(arguments)?;
  let reserved = VERSION_WARNING.with(|slot| {
    slot
      .borrow()
      .as_ref()
      .map_or(0, |warning| format!(",\"versionWarning\":{warning}").len())
  });
  Ok(max_bytes.saturating_sub(reserved))
}

/// `--max-bytes` as a bound on returned text alone, as `read` uses it: the version warning is
/// added like the rest of the metadata, without reducing the text.
pub fn text_bytes(arguments: &Arguments) -> Result<usize> {
  let max_bytes = arguments.count("max-bytes", DEFAULT_MAX_BYTES, MAX_BYTES)?;
  let warning = crate::foundation::version_warning(Path::new(arguments.root()));
  VERSION_WARNING.with(|slot| slot.replace(warning));
  Ok(max_bytes)
}

/// The version warning recorded for the current response, if any.
pub fn take_version_warning() -> Option<Value> {
  VERSION_WARNING.with(RefCell::take)
}

/// A continuation `{version}.{key}.{offset}`. The key binds it to the
/// snapshot and options of the result it pages.
pub struct Cursor<'a> {
  pub version: &'static str,
  pub key: &'a str,
}

impl Cursor<'_> {
  pub fn encode(&self, offset: usize) -> String {
    format!("{}.{}.{offset}", self.version, self.key)
  }

  /// The offset `supplied` resumes from; 0 when absent.
  pub fn offset(&self, supplied: Option<&str>) -> Result<usize> {
    let Some(supplied) = supplied else {
      return Ok(0);
    };
    supplied
      .strip_prefix(self.version)
      .and_then(|rest| {
        rest
          .strip_prefix('.')?
          .strip_prefix(self.key)?
          .strip_prefix('.')
      })
      .filter(|offset| !offset.is_empty() && offset.bytes().all(|byte| byte.is_ascii_digit()))
      .and_then(|offset| offset.parse().ok())
      .ok_or_else(|| {
        HiveXError::new(
          "INVALID_CURSOR",
          "Continuation belongs to a different snapshot or query options",
        )
      })
  }

  /// The continuation after a page ending at `next`, if records remain.
  pub fn next(&self, next: usize, total: usize) -> Option<String> {
    (next < total).then(|| self.encode(next))
  }
}

/// Reject a continuation that starts past the end of its result.
pub fn check_offset(offset: usize, total: usize) -> Result<()> {
  if offset > 0 && offset >= total {
    return Err(HiveXError::new(
      "INVALID_CURSOR",
      "Continuation is outside this result",
    ));
  }
  Ok(())
}

/// What a response must fit: `max_bytes`, with the warnings for the declarations of other sources
/// left `unresolved` in the room its page leaves.
pub struct Budget<'a> {
  pub max_bytes: usize,
  pub unresolved: &'a [Unresolved],
}

/// Render the longest prefix of `records` whose complete response fits
/// `max_bytes`. Records are never cut: when the first does not fit,
/// `oversized` explains it.
pub fn fill<T>(
  records: impl IntoIterator<Item = T>,
  max_bytes: usize,
  render: impl Fn(&[T]) -> Value,
  oversized: impl FnOnce(&T) -> HiveXError,
) -> Result<Value> {
  let budget = Budget {
    max_bytes,
    unresolved: &[],
  };
  fill_reporting(records, &budget, |page, _| render(page), oversized)
}

/// [`fill`], reporting the budget's unresolved declarations in the room the page leaves; `render`
/// adds the warnings it receives. Records come first: the first only has to fit, and each later one
/// also keeps room for the warning that counts every unresolved declaration. The room left then
/// takes each source's warning in order and, from the first that does not fit, that counting
/// warning for the rest, which is left out only when it does not fit beside a lone record.
pub fn fill_reporting<T>(
  records: impl IntoIterator<Item = T>,
  budget: &Budget,
  render: impl Fn(&[T], &[Warning]) -> Value,
  oversized: impl FnOnce(&T) -> HiveXError,
) -> Result<Value> {
  let fits = |response: &Value| response.to_string().len() <= budget.max_bytes;
  let reserved: Vec<Warning> = summary(budget.unresolved).into_iter().collect();
  let mut page = Vec::new();
  for record in records {
    page.push(record);
    let warnings = if page.len() == 1 { &[] } else { &reserved[..] };
    if fits(&render(&page, warnings)) {
      continue;
    }
    let record = page.pop().expect("a record was just added");
    if page.is_empty() {
      return Err(oversized(&record));
    }
    break;
  }
  let mut response = render(&page, &[]);
  if !fits(&response) {
    return Err(HiveXError::new(
      "OUTPUT_LIMIT",
      "Response metadata exceeds --max-bytes",
    ));
  }
  for shown in 0..=budget.unresolved.len() {
    let (detailed, rest) = budget.unresolved.split_at(shown);
    let warnings: Vec<Warning> = (detailed.iter())
      .map(|source| source.warning.clone())
      .chain(summary(rest))
      .collect();
    let reported = render(&page, &warnings);
    if !fits(&reported) {
      break;
    }
    response = reported;
  }
  Ok(response)
}

/// The warning that counts the `unresolved` declarations a response does not detail. Its counts
/// keep it short, and archived sources need `check --historical`.
fn summary(unresolved: &[Unresolved]) -> Option<Warning> {
  let declarations: usize = unresolved.iter().map(|source| source.declarations).sum();
  (!unresolved.is_empty()).then(|| Warning {
    path: ".".to_owned(),
    message: format!(
      "Unresolved relations: {declarations} in {} more sources; check locates each, with --historical in archived sources",
      unresolved.len()
    ),
  })
}
