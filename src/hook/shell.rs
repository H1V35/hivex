//! What a shell command line runs, read from the words in command position of each of its simple
//! commands, so text in arguments or in a here-document, such as a search for `git commit`, is
//! never taken for a call.

use std::str::Chars;

/// Shell words that a command follows directly, as in `if …; then git commit; fi`.
const KEYWORDS: &[&str] = &[
  "if", "then", "elif", "else", "while", "until", "do", "!", "{",
];

/// A program that runs the command after its own options.
struct Wrapper {
  name: &'static str,
  /// The short options that take a value, in the next word when nothing follows the letter.
  short: &'static str,
  /// The long options that take a value, in the next word when they have no `=`.
  long: &'static [&'static str],
}

const fn wrapper(
  name: &'static str,
  short: &'static str,
  long: &'static [&'static str],
) -> Wrapper {
  Wrapper { name, short, long }
}

const LIMITS: &[&str] = &["--kill-after", "--signal"];

const WRAPPERS: &[Wrapper] = &[
  wrapper("env", "uCP", &["--unset", "--chdir"]),
  wrapper("command", "", &[]),
  wrapper("exec", "a", &[]),
  wrapper("time", "fo", &["--format", "--output"]),
  wrapper("nohup", "", &[]),
  wrapper(
    "sudo",
    "ughpCDRTUrt",
    &["--user", "--group", "--host", "--prompt", "--chdir"],
  ),
  wrapper("timeout", "ks", LIMITS),
  wrapper("gtimeout", "ks", LIMITS),
  wrapper("rtk", "", &[]),
];

/// The characters a backslash escapes between Bash's double quotes; before any other it is kept.
const QUOTED_ESCAPES: [char; 5] = ['$', '`', '"', '\\', '\n'];

/// Whether `line` is exactly a path to `hivex` and `hook`, read by Bash (`escapes`) or by
/// PowerShell, which runs a quoted path only after its call operator `&`.
pub fn runs_hook(line: &str, escapes: bool) -> bool {
  let line = line.trim();
  let line = match line.strip_prefix('&') {
    Some(called) if !escapes => called,
    None if !escapes && line.starts_with(['"', '\'']) => return false,
    _ => line,
  };
  matches!(Words::split(line, escapes, true).as_slice(), [words] if words.len() == 2 && program(&words[0]) == "hivex" && words[1] == "hook")
}

/// Whether `line` runs `hivex search`, `hivex read` or `hivex relations`.
pub fn recovers(line: &str, escapes: bool) -> bool {
  programs(line, escapes, true).any(|(name, arguments)| {
    name == "hivex"
      && arguments
        .first()
        .is_some_and(|command| ["search", "read", "relations"].contains(&command.as_str()))
  })
}

/// Whether `line` runs `git commit` or `gh pr create`. It is read with and without comments, so a
/// `#` wrongly taken for a comment never hides a call from the gate.
pub fn publishes(line: &str, escapes: bool) -> bool {
  [true, false].into_iter().any(|comments| {
    programs(line, escapes, comments).any(|(name, arguments)| match name.as_str() {
      "git" => git_subcommand(&arguments) == Some("commit"),
      "gh" => {
        let mut words = arguments.iter().filter(|word| !word.starts_with('-'));
        words.next().is_some_and(|word| word == "pr")
          && words.next().is_some_and(|word| word == "create")
      }
      _ => false,
    })
  })
}

/// The first word after Git's global options; `-C` and `-c` take a value.
fn git_subcommand(arguments: &[String]) -> Option<&str> {
  let mut words = arguments.iter();
  while let Some(word) = words.next() {
    match word.as_str() {
      "-C" | "-c" => {
        words.next();
      }
      option if option.starts_with('-') => {}
      _ => return Some(word),
    }
  }
  None
}

/// Each simple command's program, without its directory or `.exe`, and its arguments.
fn programs(
  line: &str,
  escapes: bool,
  comments: bool,
) -> impl Iterator<Item = (String, Vec<String>)> {
  Words::split(line, escapes, comments)
    .into_iter()
    .filter_map(|words| {
      let start = command_start(&words)?;
      Some((
        program(&words[start]).to_owned(),
        words[start + 1..].to_vec(),
      ))
    })
}

/// Where the command that `words` run starts, after shell keywords, variable assignments and
/// wrappers; `None` when they run none.
fn command_start(words: &[String]) -> Option<usize> {
  let mut index = 0;
  loop {
    let word = words.get(index)?.as_str();
    index += 1;
    if KEYWORDS.contains(&word) || assignment(word) {
      continue;
    }
    let Some(wrapper) = WRAPPERS
      .iter()
      .find(|wrapper| wrapper.name == program(word))
    else {
      return Some(index - 1);
    };
    index += wrapper.own_words(&words[index..])?;
  }
}

impl Wrapper {
  /// How many of the words after the wrapper are its own: its options with their values and the
  /// limit of `timeout` or the subcommand of `rtk`. `None` when it only describes the command.
  fn own_words(&self, words: &[String]) -> Option<usize> {
    let mut count = 0;
    while let Some(option) = words.get(count).filter(|word| word.starts_with('-')) {
      if self.describes(option) {
        return None;
      }
      count += if self.takes_next(option) { 2 } else { 1 };
    }
    let next = words.get(count).map(String::as_str);
    let positional = match self.name {
      "timeout" | "gtimeout" => true,
      "rtk" => matches!(next, Some("bypass" | "proxy")),
      _ => false,
    };
    Some(count + usize::from(positional))
  }

  /// Whether `option` makes the wrapper describe the command instead of running it: `command -v`
  /// and `sudo -l`.
  fn describes(&self, option: &str) -> bool {
    let letters = match self.name {
      "command" => "vV",
      "sudo" => "l",
      _ => return false,
    };
    if option.starts_with("--") {
      return option == "--list";
    }
    // The letters after one that takes a value are that value, as in `-ulola`.
    option
      .chars()
      .take_while(|letter| !self.short.contains(*letter))
      .any(|letter| letters.contains(letter))
  }

  /// Whether the value of `option` is the next word: `-u name` and `-nu name`, not `-uname`.
  fn takes_next(&self, option: &str) -> bool {
    self.long.contains(&option)
      || !option.starts_with("--")
        && option
          .find(|letter| self.short.contains(letter))
          .is_some_and(|index| index + 1 == option.len())
  }
}

/// The program a path to an executable names, without its directory or `.exe`.
pub fn program(path: &str) -> &str {
  let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
  file
    .strip_suffix(".exe")
    .or_else(|| file.strip_suffix(".EXE"))
    .unwrap_or(file)
}

fn assignment(word: &str) -> bool {
  word.split_once('=').is_some_and(|(name, _)| {
    !name.is_empty() && name.chars().all(|c| c == '_' || c.is_ascii_alphanumeric())
  })
}

/// The rest of the current line, without its line break; `None` at the end of the text.
fn next_line(rest: &mut Chars) -> Option<String> {
  let text = rest.as_str();
  if text.is_empty() {
    return None;
  }
  let (line, remaining) = text.split_once('\n').unwrap_or((text, ""));
  *rest = remaining.chars();
  Some(line.to_owned())
}

/// A here-document's delimiter word after quote removal: quoted parts are taken literally and a
/// backslash keeps the next character.
fn delimiter(rest: &mut Chars) -> String {
  let mut word = String::new();
  let mut quote = None;
  while let Some(character) = rest.clone().next() {
    match (quote, character) {
      (None, c) if c.is_whitespace() || ";&|()<>".contains(c) => break,
      (None, '\'' | '"') => quote = Some(character),
      (Some(open), c) if c == open => quote = None,
      (None, '\\') => {
        rest.next();
        word.extend(rest.clone().next().filter(|c| *c != '\n'));
      }
      (Some('"'), '\\') if rest.as_str()[1..].starts_with(QUOTED_ESCAPES) => {
        rest.next();
        word.extend(rest.clone().next().filter(|c| *c != '\n'));
      }
      _ => word.push(character),
    }
    rest.next();
  }
  word
}

/// The words of each simple command in a line, split at `;`, `&`, `|`, parentheses and line breaks
/// outside quotes, leaving out comments and here-document bodies. In Bash a backslash escapes the
/// next character, between double quotes only the characters Bash lets it escape; PowerShell paths
/// keep theirs.
struct Words {
  commands: Vec<Vec<String>>,
  word: Option<String>,
  quote: Option<char>,
  escapes: bool,
  /// Whether to leave out comments.
  comments: bool,
  /// The character before the current one.
  previous: Option<char>,
  /// How many `${` are open, inside which `#` is an operator or text.
  expansions: usize,
  /// Whether a Bash backtick substitution is open.
  substitution: bool,
  /// Delimiters of the here-documents whose bodies start on the next line, and whether `<<-` lets
  /// their lines start with tabs.
  documents: Vec<(String, bool)>,
}

impl Words {
  fn split(line: &str, escapes: bool, comments: bool) -> Vec<Vec<String>> {
    let mut words = Self {
      commands: vec![Vec::new()],
      word: None,
      quote: None,
      escapes,
      comments,
      previous: None,
      expansions: 0,
      substitution: false,
      documents: Vec::new(),
    };
    let mut characters = line.chars();
    while let Some(character) = characters.next() {
      match words.quote {
        Some(quote) => words.quoted(quote, character, &mut characters),
        None => words.unquoted(character, &mut characters),
      }
      words.previous = Some(character);
    }
    words.end_word();
    words.commands
  }

  fn quoted(&mut self, quote: char, character: char, rest: &mut Chars) {
    match character {
      _ if character == quote => self.quote = None,
      '\\' if quote == '"' && self.escapes && rest.as_str().starts_with(QUOTED_ESCAPES) => {
        self.push(rest.next().filter(|c| *c != '\n'));
      }
      _ => self.push(Some(character)),
    }
  }

  fn unquoted(&mut self, character: char, rest: &mut Chars) {
    match character {
      '\'' | '"' => {
        self.quote = Some(character);
        self.word.get_or_insert_with(String::new);
      }
      // A backslash before a line break continues the line.
      '\\' if self.escapes => self.push(rest.next().filter(|c| *c != '\n')),
      '<' if rest.as_str().starts_with('<') => self.here_document(rest),
      '<' if !self.escapes && self.comments && rest.as_str().starts_with('#') => {
        let text = rest.as_str();
        *rest = text.split_once("#>").map_or("", |(_, after)| after).chars();
      }
      '#' if self.starts_comment() => self.skip_comment(rest),
      '\n' => {
        self.separate();
        self.skip_documents(rest);
      }
      ';' | '&' | '|' | '(' | ')' | '\r' => self.separate(),
      _ if character.is_whitespace() => self.end_word(),
      _ => {
        self.nest(character);
        self.push(Some(character));
      }
    }
  }

  /// Follows the `${…}` and backtick substitutions that `character` opens or closes.
  fn nest(&mut self, character: char) {
    match character {
      '{' if self.previous == Some('$') => self.expansions += 1,
      '}' => self.expansions = self.expansions.saturating_sub(1),
      '`' if self.escapes => self.substitution = !self.substitution,
      _ => {}
    }
  }

  /// Whether a `#` here opens a comment: at the start of a word, after a blank, `;` or a line
  /// break, also one that a backslash continues, and outside `${…}`. After any other character,
  /// such as in `^(#|$)`, it is text.
  fn starts_comment(&self) -> bool {
    self.comments
      && self.word.is_none()
      && self.expansions == 0
      && self
        .previous
        .is_none_or(|character| matches!(character, ';' | '\\') || character.is_whitespace())
  }

  /// Skips a comment up to its line break, which still ends the command, or to the backtick that
  /// closes the substitution it is in.
  fn skip_comment(&self, rest: &mut Chars) {
    let text = rest.as_str();
    let end = text.find(|c| c == '\n' || c == '`' && self.substitution);
    *rest = text[end.unwrap_or(text.len())..].chars();
  }

  /// Reads `<<` or `<<-` and its delimiter; `<<<` is a here-string, whose word stays an argument.
  fn here_document(&mut self, rest: &mut Chars) {
    self.end_word();
    rest.next();
    if rest.as_str().starts_with('<') {
      rest.next();
      return;
    }
    let tabs = rest.as_str().starts_with('-');
    *rest = rest.as_str()[usize::from(tabs)..]
      .trim_start_matches([' ', '\t'])
      .chars();
    let delimiter = delimiter(rest);
    self.documents.push((delimiter, tabs));
  }

  /// Skips the bodies of the here-documents opened on the line just ended.
  fn skip_documents(&mut self, rest: &mut Chars) {
    for (delimiter, tabs) in std::mem::take(&mut self.documents) {
      while let Some(line) = next_line(rest) {
        let line = if tabs {
          line.trim_start_matches('\t')
        } else {
          &line
        };
        if line.trim_end_matches('\r') == delimiter {
          break;
        }
      }
    }
  }

  fn separate(&mut self) {
    self.end_word();
    self.commands.push(Vec::new());
  }

  fn push(&mut self, character: Option<char>) {
    if let Some(character) = character {
      self.word.get_or_insert_with(String::new).push(character);
    }
  }

  fn end_word(&mut self) {
    if let (Some(word), Some(command)) = (self.word.take(), self.commands.last_mut()) {
      command.push(word);
    }
  }
}
