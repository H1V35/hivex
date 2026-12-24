use crate::support::{Project, list, subset};
use serde_json::{Value, json};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::process::Command;

const DATED_TEMPLATES: [&str; 9] = [
  "docs/README.md",
  "docs/PRD.md",
  "docs/CONTEXT.md",
  "docs/adr/README.md",
  "docs/guidelines/engineering.md",
  "docs/guidelines/triage-labels.md",
  "docs/procedures/issue-tracker.md",
  "docs/procedures/independent-review.md",
  "docs/procedures/self-hosted-runners.md",
];

#[test]
fn empty_project_initialization_creates_the_complete_foundation() {
  let p = Project::new();
  let before = utc_date();
  let result = p.ok(&["init"]);
  subset(
    &result,
    &json!({"command":"init","modelCalls":0,"updated":[]}),
  );
  for file in ["AGENTS.md", "hivex.json", ".gitignore"]
    .into_iter()
    .chain(DATED_TEMPLATES)
  {
    assert!(list(&result, "created").contains(&json!(file)));
    assert_ne!(fs::read(p.path(file)).unwrap().len(), 0);
  }
  let today = utc_date();
  let map = fs::read_to_string(p.path("docs/README.md")).unwrap();
  let created = map
    .lines()
    .find_map(|line| line.strip_prefix("created_at: "))
    .unwrap();
  assert!(before.is_none_or(
    |before| created == before.trim() || Some(created) == today.as_deref().map(str::trim)
  ));
  for file in DATED_TEMPLATES {
    let text = fs::read_to_string(p.path(file)).unwrap();
    assert!(text.contains(&format!("created_at: {created}")));
    let header = text
      .strip_prefix("---\n")
      .unwrap()
      .split_once("\n---\n")
      .unwrap()
      .0;
    let keys: Vec<_> = header
      .lines()
      .filter_map(|line| line.split_once(':').map(|(key, _)| key))
      .collect();
    assert_eq!(keys, ["title", "status", "created_at", "tags"]);
    assert!(!text.contains("updated_at:"));
    assert!(!text.contains("archived_at:"));
  }

  // Claude Code reads AGENTS.md natively; init no longer adds a CLAUDE.md import.
  assert!(!p.path("CLAUDE.md").exists());
  assert!(
    !fs::read_to_string(p.path("AGENTS.md"))
      .unwrap()
      .starts_with("---\n")
  );
  assert!(p.read_json("hivex.json").get("archive").is_some());
  assert!(p.read_json("hivex.json").get("history").is_none());
  for skill in [
    "hivex",
    "hivex-design",
    "hivex-document",
    "hivex-implement",
    "hivex-review",
    "hivex-git",
  ] {
    // Claude Code reads only `.claude/skills`, which holds a real copy, not a link.
    let copy = format!(".agents/skills/{skill}/SKILL.md");
    let claude = format!(".claude/skills/{skill}/SKILL.md");
    assert!(list(&result, "created").contains(&json!(copy)));
    assert!(list(&result, "created").contains(&json!(claude)));
    assert_eq!(
      fs::read(p.path(&claude)).unwrap(),
      fs::read(p.path(&copy)).unwrap()
    );
    assert!(fs::read_link(p.path(&format!(".claude/skills/{skill}"))).is_err());
  }
  // Skills are complete copies, including references, assets and language templates.
  assert_eq!(
    fs::read(p.path(".agents/skills/hivex/templates/README.md")).unwrap(),
    include_bytes!("../../skills/hivex/templates/README.md")
  );
  assert!(
    p.path(".agents/skills/hivex-git/assets/labels.json")
      .is_file()
  );
  assert_eq!(
    p.read_json("hivex.json")["version"],
    env!("CARGO_PKG_VERSION")
  );
  assert!(!p.path(".hivex/knowledge.sqlite").exists());
}

#[test]
fn initialization_ignores_local_state() {
  let p = Project::new();
  p.ok(&["init"]);
  assert_eq!(
    fs::read_to_string(p.path(".gitignore")).unwrap(),
    "/.hivex/\n"
  );
}

#[test]
fn initialization_keeps_existing_ignore_rules_unless_a_later_negation_follows() {
  for newline in ["\n", "\r\n"] {
    let p = Project::new();
    let ignore =
      format!("node_modules{newline}!.env.example{newline}/.hivex/{newline}.env*.local{newline}");
    p.write(".gitignore", &ignore);
    p.ok(&["init"]);
    assert_eq!(fs::read_to_string(p.path(".gitignore")).unwrap(), ignore);
    subset(&p.ok(&["init"]), &json!({"created":[],"updated":[]}));

    let p = Project::new();
    let ignore = format!("/.hivex/{newline}!.env.example{newline}");
    p.write(".gitignore", &ignore);
    p.ok(&["init"]);
    assert_eq!(
      fs::read_to_string(p.path(".gitignore")).unwrap(),
      format!("{ignore}/.hivex/{newline}")
    );
    subset(&p.ok(&["init"]), &json!({"created":[],"updated":[]}));
  }
}

#[test]
fn cjk_source_order_and_page_boundaries_remain_compatible() {
  let p = Project::new();
  for (name, text) in [
    ("中.md", "# First common ideograph\n"),
    ("文.md", "# Second common ideograph\n"),
    ("𠀀.md", "# Supplementary ideograph\n"),
  ] {
    p.write(name, text);
  }
  assert_eq!(paths(&p.ok(&["sources"])), ["中.md", "文.md", "𠀀.md"]);
  assert_eq!(paths(&p.ok(&["sources", "--limit", "1"])), ["中.md"]);
}

fn paths(value: &Value) -> Vec<&str> {
  list(value, "documents")
    .iter()
    .map(|doc| doc["path"].as_str().unwrap())
    .collect()
}
fn document<'a>(value: &'a Value, path: &str) -> &'a Value {
  list(value, "documents")
    .iter()
    .find(|doc| doc["path"] == path)
    .unwrap()
}

#[test]
fn help_errors_and_bounded_diagnostics() {
  let p = Project::new();
  p.write("a.md", "# One\n");
  assert_eq!(p.ok(&[])["application"], "hivex");
  assert_eq!(p.ok(&["--help"])["application"], "hivex");
  for (args, code) in [
    (vec!["unknown"], "INVALID_ARGUMENT"),
    (vec!["--unknown"], "INVALID_ARGUMENT"),
    (vec!["-x"], "INVALID_ARGUMENT"),
    (vec!["-abc"], "INVALID_ARGUMENT"),
    (vec!["unknown", "--unknown"], "INVALID_ARGUMENT"),
    (vec!["sources", "--unknown"], "INVALID_ARGUMENT"),
    (vec!["sources", "--root"], "INVALID_ARGUMENT"),
    (vec!["sources", "--root", "--unknown"], "INVALID_ARGUMENT"),
    (vec!["sources", "extra"], "INVALID_ARGUMENT"),
    (vec!["read"], "INVALID_ARGUMENT"),
    (vec!["read", "missing.md"], "SOURCE_NOT_FOUND"),
    (vec!["read", "a.md", "--from", "0"], "INVALID_ARGUMENT"),
    (vec!["read", "a.md", "--max-bytes", "1"], "OUTPUT_LIMIT"),
    (vec!["init", "extra"], "INVALID_ARGUMENT"),
  ] {
    assert_eq!(p.error(&args)["error"]["code"], code, "{args:?}");
  }
  let error = p.error(&["read", &"😀".repeat(200)]);
  subset(
    &error,
    &json!({"error":{"code":"SOURCE_NOT_FOUND","details":{"omitted":true},"messageTruncated":true}}),
  );
  assert_eq!(error["error"]["message"].as_str().unwrap().len(), 254);
}

#[test]
fn discovery_exact_hashes_links_and_custom_layout() {
  let p = Project::new();
  p.write("hivex.json", "\u{feff}{\"include\":[\"**/*.md\"]}");
  let text = "---\ntitle: Package choice\nstatus: draft\n---\n\nSee [module](../module.md).\r\n";
  p.write("packages/core/decision.md", text);
  p.write("packages/module.md", "# Module\n");
  p.write("packages/vendor/ignored.md", "# Vendor\n");
  p.write(".private/ignored.md", "# Private\n");
  let result = p.ok(&["sources"]);
  assert_eq!(
    paths(&result),
    ["packages/core/decision.md", "packages/module.md"]
  );
  subset(&result, &json!({"origin":"current-worktree","warnings":[]}));
  subset(
    document(&result, "packages/core/decision.md"),
    &json!({"hash":"c2e968f15088b7999576c97d666cd94d938b6160777a67a14036763aa03b9e30","title":"Package choice","status":"draft","links":["packages/module.md"]}),
  );
  assert!(
    document(&result, "packages/core/decision.md")
      .get("text")
      .is_none()
  );
  let read = p.ok(&["read", "packages/core/decision.md"]);
  assert_eq!(read["text"], text);
  assert!(read["source"].get("text").is_none());
  assert!(read["continuation"].is_null());
  p.write("packages/module.md", "# Changed\n");
  assert_ne!(result["snapshot"], p.ok(&["sources"])["snapshot"]);
  p.json("hivex.json", &json!({"include":["packages/core/**/*.md"]}));
  assert_eq!(paths(&p.ok(&["sources"])), ["packages/core/decision.md"]);
  p.json(
    "hivex.json",
    &json!({"version":1,"collections":[{"id":"legacy","include":["docs/**/*.md"]}]}),
  );
  assert!(
    p.error(&["sources"])["error"]["message"]
      .as_str()
      .unwrap()
      .contains("legacy collections")
  );
  for config in [
    json!({"archive":[],"history":[]}),
    json!({"archive":null}),
    json!({"archive":"docs/**"}),
    json!({"archive":["../outside.md"]}),
    // globset rejects alternates nested more than 100 deep, and an unknown
    // `[:name:]` stands for `[`, leaving this class open.
    json!({"include":[format!("{}a{}", "{".repeat(101), "}".repeat(101))]}),
    json!({"include":["docs/[[:bogus:].md"]}),
  ] {
    p.json("hivex.json", &config);
    assert_eq!(p.error(&["sources"])["error"]["code"], "INVALID_CONFIG");
  }
}

#[test]
fn every_command_rejects_a_version_that_names_no_release() {
  let p = Project::new();
  p.write("a.md", "# A\n");
  // `+1.2.3` and `01.2.3` parse as numbers, but no release tag is written that way.
  for version in ["latest", "1.2", "1.2.3.4", "+1.2.3", "01.2.3"] {
    p.json("hivex.json", &json!({"version": version}));
    for command in [
      &["sources"][..],
      &["search", "a"],
      &["read", "a.md"],
      &["relations", "a.md"],
      &["check"],
      &["init"],
      &["update"],
    ] {
      let code = &p.error(command)["error"]["code"];
      assert_eq!(code, "INVALID_CONFIG", "{command:?} {version}");
    }
  }
}

#[test]
fn source_range_boundaries_preserve_separators_and_unicode() {
  let p = Project::new();
  let text = "\u{feff}# Title\rLine 😀\r\nThird é\nLast\r\n";
  p.write("mixed.md", text);
  p.write("empty.md", "");
  p.write("trailing.md", "a\n\n");
  subset(
    &p.ok(&["read", "mixed.md"]),
    &json!({"lineStart":1,"lineEnd":4,"text":text,"truncated":false}),
  );
  for (args, expected) in [
    (
      vec!["--from", "1", "--to", "1"],
      json!({"text":"\u{feff}# Title","lineEnd":1,"continuation":{"from":2,"to":4,"reason":"range"}}),
    ),
    (
      vec!["--from", "2", "--to", "3"],
      json!({"text":"Line 😀\r\nThird é","lineStart":2,"lineEnd":3,"continuation":{"from":4,"reason":"range"}}),
    ),
    (
      vec!["--max-bytes", "12"],
      json!({"text":"\u{feff}# Title","lineEnd":1,"truncated":true,"continuation":{"from":2,"reason":"max-bytes"}}),
    ),
    (
      vec!["--max-bytes", "24"],
      json!({"text":"\u{feff}# Title\rLine 😀","lineEnd":2,"truncated":true,"continuation":{"from":3,"reason":"max-bytes"}}),
    ),
    (
      vec!["--max-bytes", "36"],
      json!({"text":"\u{feff}# Title\rLine 😀\r\nThird é","lineEnd":3,"truncated":true,"continuation":{"from":4,"to":4,"reason":"max-bytes"}}),
    ),
    // A cut range resumes to the end it was asked for, not to the end of the source.
    (
      vec!["--to", "3", "--max-bytes", "12"],
      json!({"lineEnd":1,"truncated":true,"continuation":{"from":2,"to":3,"reason":"max-bytes"}}),
    ),
  ] {
    let mut command = vec!["read", "mixed.md"];
    command.extend(args);
    subset(&p.ok(&command), &expected);
  }
  subset(
    &p.ok(&["read", "empty.md"]),
    &json!({"text":"","lineStart":1,"lineEnd":1}),
  );
  subset(
    &p.ok(&["read", "trailing.md"]),
    &json!({"text":"a\n\n","lineEnd":2}),
  );
  assert_eq!(
    p.error(&["read", "mixed.md", "--max-bytes", "1"])["error"]["code"],
    "OUTPUT_LIMIT"
  );
  assert!(
    p.error(&["read", "mixed.md", "--from", "4", "--to", "2"])["error"]["message"]
      .as_str()
      .unwrap()
      .contains("outside the source")
  );
}

#[test]
fn a_conditional_read_omits_the_text_of_the_version_the_caller_holds() {
  let p = Project::new();
  p.write("a.md", "# A\nFirst rule.\n");
  let full = p.ok(&["read", "a.md"]);
  assert_eq!(full["unchanged"], false);
  let version = full["source"]["hash"].as_str().unwrap().to_owned();
  let same = p.ok(&["read", "a.md", "--from", "2", "--if-changed", &version]);
  subset(
    &same,
    &json!({"unchanged": true, "lineStart": 2, "lineEnd": 2, "source": {"hash": version, "id": "a.md"}}),
  );
  assert!(same.get("text").is_none());
  assert_eq!(
    p.error(&["read", "a.md", "--from", "3", "--if-changed", &version])["error"]["code"],
    "INVALID_RANGE"
  );
  assert_eq!(
    p.error(&["read", "a.md", "--if-changed", &version.to_uppercase()])["error"]["code"],
    "INVALID_ARGUMENT"
  );
  p.write("old.md", "# Old\nRetired rule.\n");
  let old = p.ok(&["read", "old.md"])["source"]["hash"]
    .as_str()
    .unwrap()
    .to_owned();
  p.json("hivex.json", &json!({"archive": ["old.md"]}));
  assert_eq!(
    p.ok(&["read", "old.md", "--if-changed", &old])["source"]["historical"],
    true
  );
  p.write("a.md", "# A\nChanged rule.\n");
  let changed = p.ok(&["read", "a.md", "--if-changed", &version]);
  assert_eq!(changed["unchanged"], false);
  assert_eq!(changed["text"], "# A\nChanged rule.\n");
  assert_ne!(changed["source"]["hash"], version.as_str());
}

#[test]
fn bounded_read_does_not_materialize_millions_of_blank_lines() {
  let p = Project::new();
  p.write("blank.md", "\n".repeat(16 * 1024 * 1024));
  let read = p.ok(&["read", "blank.md", "--max-bytes", "16384"]);
  assert!(read["truncated"].as_bool().unwrap());
  assert!(read["text"].as_str().unwrap().len() <= 16384);
  assert!(read["continuation"]["from"].as_u64().unwrap() > 16000);
}

#[test]
fn glob_matrix_keeps_explicit_hidden_and_vendor_selection() {
  let p = Project::new();
  for name in [
    ".decisions/e.md",
    ".git/secret.md",
    "a.md",
    "docs/b.md",
    "docs/c.markdown",
    "docs/deep/d.md",
    "vendor/f.md",
  ] {
    p.write(name, "# Rule\n");
  }
  for (config, expected) in [
    (
      json!({"include":["**/*.{md,markdown}"]}),
      vec!["a.md", "docs/b.md", "docs/c.markdown", "docs/deep/d.md"],
    ),
    (
      json!({"include":["docs/?.md",".decisions/**","vendor/**"]}),
      vec![".decisions/e.md", "docs/b.md", "vendor/f.md"],
    ),
    (
      json!({"include":["docs/[bc].*"]}),
      vec!["docs/b.md", "docs/c.markdown"],
    ),
    // `**` crosses `/` only as a whole path component; inside one it is two `*`.
    (json!({"include":["docs/**/b.md"]}), vec!["docs/b.md"]),
    (json!({"include":["docs**b.md"]}), vec![]),
    // Each alternate is parsed on its own: a leading `**/` crosses `/` even after `docs`.
    (
      json!({"include":["docs{**/,x/}d.md"]}),
      vec!["docs/deep/d.md"],
    ),
    // No character class matches `/`, and `[[:name:]]` is a POSIX class (globset 0.4.22).
    (json!({"include":["docs[!x]b.md"]}), vec![]),
    (
      json!({"include":["docs/[[:alpha:]].md"]}),
      vec!["docs/b.md"],
    ),
    // Alternates nested 100 deep are the deepest accepted.
    (
      json!({"include":[format!("{}a{}.md", "{".repeat(100), "}".repeat(100))]}),
      vec!["a.md"],
    ),
    (json!({"include":["!!a.md"]}), vec!["a.md"]),
    (
      json!({"include":["!!!a.md"]}),
      vec!["docs/b.md", "docs/c.markdown", "docs/deep/d.md"],
    ),
    (json!({"exclude":["!!docs/**"]}), vec!["a.md"]),
    (json!({"exclude":["!docs/deep/**"]}), vec!["docs/deep/d.md"]),
    (
      json!({"exclude":["docs/*"]}),
      vec!["a.md", "docs/deep/d.md"],
    ),
    (
      json!({"exclude":["docs/**"],"archive":["docs/deep/**"]}),
      vec!["a.md"],
    ),
    (
      json!({"include":["docs\\**\\*.md"]}),
      vec!["docs/b.md", "docs/deep/d.md"],
    ),
    (json!({"include":[".git/**"]}), vec![]),
  ] {
    p.json("hivex.json", &config);
    assert_eq!(paths(&p.ok(&["sources"])), expected, "{config}");
  }
}

#[test]
fn generated_rust_outputs_are_skipped_unless_explicitly_selected() {
  let p = Project::new();
  p.write("docs/current.md", "# Current\n");
  p.write("target/generated.md", "# Generated\n");
  assert_eq!(paths(&p.ok(&["sources"])), ["docs/current.md"]);
  p.json("hivex.json", &json!({"include":["target/**/*.md"]}));
  assert_eq!(paths(&p.ok(&["sources"])), ["target/generated.md"]);
  p.json("hivex.json", &json!({"include":["!!target/**/*.md"]}));
  assert_eq!(paths(&p.ok(&["sources"])), ["target/generated.md"]);
}

// Symbolic links need extra privileges on Windows.
#[cfg(unix)]
#[test]
fn selecting_nested_generated_docs_does_not_open_a_root_build_tree() {
  let p = Project::new();
  p.write("docs/target/decision.md", "# Selected\n");
  p.write("target/unselected.md", "# Build output\n");
  symlink("missing", p.path("target/unselected-link.md")).unwrap();
  p.json("hivex.json", &json!({"include":["docs/target/**/*.md"]}));
  let sources = p.ok(&["sources"]);
  assert_eq!(paths(&sources), ["docs/target/decision.md"]);
  assert_eq!(sources["warnings"].as_array().unwrap().len(), 0);
  symlink("missing", p.path("docs/target/excluded-link.md")).unwrap();
  p.write("other.md", "# Ordinary\n");
  p.json("hivex.json", &json!({"include":["!docs/target/**/*.md"]}));
  let excluded = p.ok(&["sources"]);
  assert_eq!(paths(&excluded), ["other.md"]);
  assert_eq!(excluded["warnings"].as_array().unwrap().len(), 0);
}

// Symbolic links need extra privileges on Windows.
#[cfg(unix)]
#[test]
fn only_links_that_could_hold_selected_sources_make_coverage_partial() {
  let p = Project::new();
  p.write("docs/guide.md", "# Guide\n");
  p.write("other/notes.md", "# Notes\n");
  symlink("missing", p.path("link")).unwrap();
  symlink("missing", p.path("README.md")).unwrap();
  symlink("missing", p.path("docs/shared")).unwrap();
  for index in 0..400 {
    symlink("missing", p.path(&format!("other/dependency-link-{index}"))).unwrap();
  }
  let linked = |config: serde_json::Value| -> Vec<String> {
    p.json("hivex.json", &config);
    let search = p.ok(&["search", "guide"]);
    let warnings = list(&search, "warnings");
    let coverage = if warnings.is_empty() {
      "selected-sources"
    } else {
      "partial"
    };
    assert_eq!(search["coverage"], coverage, "{config}");
    assert_eq!(search["totalMatches"], 1, "{config}");
    let paths = warnings.iter().map(|warning| &warning["path"]);
    paths
      .map(|path| path.as_str().unwrap().to_owned())
      .collect()
  };
  assert_eq!(linked(json!({"include":["docs/*.md"]})), [""; 0]);
  assert_eq!(linked(json!({"include":["docs/**/*.md"]})), ["docs/shared"]);
  // A selected file, an archive, and alternates across `/`, which may reach any directory but an
  // excluded one.
  assert_eq!(
    linked(json!({"include":["docs/*.md","README.md"]})),
    ["README.md"]
  );
  assert_eq!(
    linked(json!({"include":["docs/*.md"],"archive":["link/old/*.md"]})),
    ["link"]
  );
  assert_eq!(
    linked(json!({"include":["{docs/shared,docs}/*.md"],"exclude":["other/**","link/**"]})),
    ["docs/shared", "README.md"]
  );
}

// Symbolic links need extra privileges on Windows.
#[cfg(unix)]
#[test]
fn excluded_subtrees_symlinks_invalid_utf8_and_history_are_bounded() {
  let p = Project::new();
  let outside = Project::new();
  outside.write("secret.md", "# Secret\n");
  p.write("app/docs.md", "# Good\n");
  p.write("app/ios/top.md", "# Generated\n");
  p.write("app/ios/nested/guide.md", "# Nested\n");
  symlink(
    outside.path("secret.md"),
    p.path("app/ios/nested/outside.md"),
  )
  .unwrap();
  p.json(
    "hivex.json",
    &json!({"include":["app/**/*.md"],"exclude":["app/ios/**"]}),
  );
  let result = p.ok(&["sources"]);
  assert_eq!(paths(&result), ["app/docs.md"]);
  assert_eq!(list(&result, "warnings").len(), 0);
  for (exclude, expected) in [
    ("app/ios/*", vec!["app/docs.md", "app/ios/nested/guide.md"]),
    ("!app/ios/nested/**", vec!["app/ios/nested/guide.md"]),
  ] {
    p.json(
      "hivex.json",
      &json!({"include":["app/**/*.md"],"exclude":[exclude]}),
    );
    let result = p.ok(&["sources"]);
    assert_eq!(paths(&result), expected);
    assert_eq!(
      result["warnings"],
      json!([{"message":"Skipped symbolic link","path":"app/ios/nested/outside.md"}])
    );
  }
  // Source listing and reading keep their original warning key order.
  let warning =
    r#""warnings":[{"message":"Skipped symbolic link","path":"app/ios/nested/outside.md"}]"#;
  for args in [&["sources"][..], &["read", "app/ios/nested/guide.md"]] {
    let output = String::from_utf8(p.raw(args).stdout).unwrap();
    assert!(output.contains(warning), "{args:?}: {output}");
  }
  p.write("app/invalid.md", [195, 40]);
  p.json("hivex.json", &json!({"include":["app/**/*.md"]}));
  assert!(p.ok(&["sources"])["warnings"].to_string().contains("UTF-8"));
  let archive = Project::new();
  for index in 0..2048 {
    archive.write(&format!("archive/{index}.md"), "# Old\n");
  }
  archive.write("current.md", "# Current\n");
  archive.json("hivex.json", &json!({"archive":["archive/**/*.md"]}));
  subset(
    &archive.ok(&["read", "current.md"]),
    &json!({"source":{"historical":false},"text":"# Current\n"}),
  );
  assert_eq!(
    archive.ok(&["read", "archive/0.md"])["source"]["historical"],
    true
  );
  archive.json(
    "hivex.json",
    &json!({"archive":["archive/**"],"exclude":["archive/**"]}),
  );
  assert_eq!(
    archive.error(&["read", "archive/0.md"])["error"]["code"],
    "SOURCE_NOT_FOUND"
  );
}

// Symbolic links need extra privileges on Windows.
#[cfg(unix)]
#[test]
fn initialization_is_repeatable_preserves_owned_bytes_and_git_visibility() {
  let p = Project::new();
  let config = "{\"include\":[\"custom/**/*.md\"]}\r\n";
  p.write("hivex.json", config);
  p.write("docs/CONTEXT.md", "# Owner context\r\n");
  p.write("CLAUDE.md", "# Owner instructions\r\n");
  p.write(".agents/skills/hivex/SKILL.md", "# Owner skill\n");
  fs::create_dir_all(p.path(".claude/skills")).unwrap();
  symlink("missing-owner-skill", p.path(".claude/skills/hivex-review")).unwrap();
  p.write(".hivex/graph.json", "{\"graph\":\"owned\"}\n");
  p.write(
    ".gitignore",
    "!/.hivex/\r\n/.hivex/*\r\n!/.hivex/graph.json\r\n.hivex/\r\n!/.hivex/knowledge.sqlite",
  );
  p.git(&["init", "-q"]);
  subset(
    &p.ok(&["init"]),
    &json!({"command":"init","modelCalls":0,"updated":[".gitignore"]}),
  );
  let ignore = fs::read(p.path(".gitignore")).unwrap();
  subset(
    &p.ok(&["init"]),
    &json!({"created":[],"updated":[],"modelCalls":0}),
  );
  assert_eq!(fs::read(p.path(".gitignore")).unwrap(), ignore);
  assert_eq!(fs::read_to_string(p.path("hivex.json")).unwrap(), config);
  assert_eq!(
    fs::read_to_string(p.path("CLAUDE.md")).unwrap(),
    "# Owner instructions\r\n"
  );
  assert_eq!(
    fs::read_to_string(p.path(".agents/skills/hivex/SKILL.md")).unwrap(),
    "# Owner skill\n"
  );
  assert_eq!(
    fs::read_link(p.path(".claude/skills/hivex-review"))
      .unwrap()
      .to_str(),
    Some("missing-owner-skill")
  );
  assert_eq!(
    fs::read_to_string(p.path("docs/CONTEXT.md")).unwrap(),
    "# Owner context\r\n"
  );
  assert_eq!(
    fs::read_to_string(p.path(".hivex/graph.json")).unwrap(),
    "{\"graph\":\"owned\"}\n"
  );
  for file in [
    "AGENTS.md",
    "docs/README.md",
    "docs/PRD.md",
    "docs/adr/README.md",
    "docs/guidelines/engineering.md",
    "docs/guidelines/triage-labels.md",
    "docs/procedures/issue-tracker.md",
  ] {
    assert!(p.path(file).is_file());
  }
  for (file, code) in [(".hivex/knowledge.sqlite", 0), (".hivex/graph.json", 0)] {
    assert_eq!(
      Command::new("git")
        .current_dir(&p.root)
        .args(["check-ignore", "--no-index", "-q", "--", file])
        .status()
        .unwrap()
        .code(),
      Some(code)
    );
  }
}

#[test]
fn initialization_reports_an_unreadable_root_in_its_message() {
  let p = Project::new();
  let missing = p.path("missing");
  let mut command = p.command(&[]);
  command.arg("init").arg("--root").arg(&missing);
  let output = crate::support::bounded(command);
  assert_eq!(output.status.code(), Some(1));
  let error: Value = serde_json::from_slice(&output.stderr).unwrap();
  subset(
    &error,
    &json!({"error":{"code":"INVALID_ROOT","messageTruncated":false}}),
  );
  // The reason comes from the operating system, whose wording differs between platforms.
  let message = error["error"]["message"].as_str().unwrap();
  assert!(message.starts_with("Project root is not readable: "));
  assert!(message.ends_with("(os error 2)"));
}

// Symbolic links need extra privileges on Windows.
#[cfg(unix)]
#[test]
fn initialization_refuses_symlinks_and_conflicting_nested_ignores_atomically() {
  for relative in [
    "docs",
    ".hivex",
    ".hivex/.gitignore",
    ".agents",
    ".agents/skills",
    ".claude",
    ".claude/skills",
  ] {
    let p = Project::new();
    let outside = Project::new();
    fs::create_dir_all(p.path(relative).parent().unwrap()).unwrap();
    symlink(&outside.root, p.path(relative)).unwrap();
    assert_eq!(p.error(&["init"])["error"]["code"], "INVALID_DESTINATION");
    assert!(!p.path("AGENTS.md").exists());
    assert_eq!(fs::read_dir(&outside.root).unwrap().count(), 0);
  }
  let p = Project::new();
  p.write(".agents/skills/hivex", "occupied by an owner file");
  assert_eq!(p.error(&["init"])["error"]["code"], "INVALID_DESTINATION");
  assert!(!p.path("AGENTS.md").exists());
  assert_eq!(
    fs::read_to_string(p.path(".agents/skills/hivex")).unwrap(),
    "occupied by an owner file"
  );
  // The skills travel inside the executable, so a copy of it works anywhere.
  let p = Project::new();
  let standalone = p.path("hivex");
  fs::copy(p.command(&[]).get_program(), &standalone).unwrap();
  let mut command = Command::new(standalone);
  command
    .current_dir(&p.root)
    .env("PATH", std::env::temp_dir().join("hivex-no-hosts"))
    .arg("init");
  // Linux refuses to run a just-copied file while a process forked by a parallel test still
  // holds it open for writing ("Text file busy"); that lasts only until the fork executes.
  let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
  let mut output = command.output();
  while matches!(&output, Err(error) if error.kind() == std::io::ErrorKind::ExecutableFileBusy)
    && std::time::Instant::now() < deadline
  {
    #[expect(
      clippy::disallowed_methods,
      reason = "nothing signals the end of the busy state; the deadline only bounds a failure"
    )]
    std::thread::sleep(std::time::Duration::from_millis(20));
    output = command.output();
  }
  let output = output.unwrap();
  assert_eq!(output.status.code(), Some(0));
  assert!(p.path(".agents/skills/hivex/SKILL.md").is_file());
  for rule in ["!knowledge.sqlite", "*"] {
    let p = Project::new();
    let files = [
      (".gitignore", "/.hivex/\r\n"),
      (".hivex/graph.json", "{\"owned\":\"graph\"}\r\n"),
      ("AGENTS.md", "# Owner\r\n"),
      ("hivex.json", "{\"include\":[\"**/*.md\"]}\r\n"),
    ];
    for (file, text) in files {
      p.write(file, text);
    }
    p.write(".hivex/.gitignore", format!("# Local rules\r\n{rule}\r\n"));
    p.write(".hivex/knowledge.sqlite", [0, 255, 127, 1]);
    p.ok(&["init"]);
    for (file, text) in [files[1], files[3]] {
      assert_eq!(fs::read_to_string(p.path(file)).unwrap(), text);
    }
    // Only the skills section of AGENTS.md is HiveX's, appended in the file's line endings.
    assert_eq!(
      fs::read_to_string(p.path("AGENTS.md")).unwrap(),
      format!(
        "# Owner\r\n\r\n{}\r\n",
        crate::support::skills_section("\r\n")
      )
    );
    assert_eq!(
      fs::read_to_string(p.path(".gitignore")).unwrap(),
      "/.hivex/\r\n"
    );
    subset(&p.ok(&["init"]), &json!({"created":[],"updated":[]}));
    assert_eq!(
      fs::read(p.path(".hivex/knowledge.sqlite")).unwrap(),
      [0, 255, 127, 1]
    );
    assert!(p.path("docs/PRD.md").exists());
  }
  for text in ["", " \t\r\n", "# Local state\r\n\r\n# No active rules\r\n"] {
    let p = Project::new();
    p.write(".hivex/.gitignore", text);
    p.ok(&["init"]);
    assert_eq!(
      fs::read_to_string(p.path(".hivex/.gitignore")).unwrap(),
      text
    );
    subset(&p.ok(&["init"]), &json!({"created":[],"updated":[]}));
  }
}

#[test]
fn initialization_preserves_all_markdown_extensions_and_marks_history() {
  for extension in ["md", "markdown", "mdown"] {
    let p = Project::new();
    let names = [
      format!("guide.{extension}"),
      format!("docs/archive/old.{extension}"),
      format!("packages/core/docs/archive/old.{extension}"),
    ];
    for name in &names {
      p.write(name, "# Existing source\n\nKeep the original evidence.\n");
      assert_eq!(p.ok(&["read", name])["source"]["historical"], false);
    }
    p.ok(&["init"]);
    for (index, name) in names.iter().enumerate() {
      subset(
        &p.ok(&["read", name]),
        &json!({"text":"# Existing source\n\nKeep the original evidence.\n","source":{"historical":index>0}}),
      );
    }
  }
}

#[test]
fn legacy_source_byte_budgets_have_exact_page_boundaries() {
  let p = Project::new();
  for (file, text) in [
    ("b.md", "# Upper\n"),
    ("c.md", "# A\n"),
    (
      "docs/aliases.md",
      "---\ntitle: &title Wrong\nstatus: *title\n---\n# Alias fallback\n",
    ),
    (
      "docs/anchor.md",
      "---\ntitle: &title Anchored title\nstatus: accepted\n---\n# Fallback\n",
    ),
    ("docs/archive/old.md", "# Old\n"),
    (
      "docs/block.md",
      "---\ntitle: |-\n  *Literal title\nstatus: accepted # *not-an-alias\n---\n# Fallback\n",
    ),
    (
      "docs/duplicates.md",
      "---\ntitle: One\ntitle: Two\n---\n# Fallback\n",
    ),
    (
      "docs/guide.md",
      "---\r\ntitle: \"Guide: decisions\"\r\nstatus: accepted\r\n---\r\n# Heading\r\n[unicode](../%F0%9F%98%80.md#part) [ref][RULE] ![image](../c.md)\r\n[RULE]: ../b.md\r\n",
    ),
    (
      "docs/heading.md",
      "# *Emphasis* and `code` ![alt](img.png) &amp; **strong**\n",
    ),
    (
      "docs/nested-heading.md",
      "> # Quoted heading\n\n# Top heading\n",
    ),
    ("é.md", "# Accent\n"),
    ("𐀀.md", "# Supplementary\n"),
    ("😀.md", "# Emoji\n"),
    ("\u{e000}.md", "# Private Unicode\n"),
  ] {
    p.write(file, text);
  }
  p.json("hivex.json", &json!({"archive":["docs/archive/**"]}));
  let result = p.ok(&["sources"]);
  assert_eq!(
    paths(&result),
    [
      "😀.md",
      "b.md",
      "c.md",
      "docs/aliases.md",
      "docs/anchor.md",
      "docs/archive/old.md",
      "docs/block.md",
      "docs/duplicates.md",
      "docs/guide.md",
      "docs/heading.md",
      "docs/nested-heading.md",
      "é.md",
      "𐀀.md",
      "\u{e000}.md"
    ]
  );
  subset(
    document(&result, "\u{e000}.md"),
    &json!({"hash":"f137c6a83e4fcb357a31725b9d6b6bc835551d1818856a419059f88f3f301396","title":"Private Unicode","historical":false}),
  );
  assert_eq!(
    document(&result, "docs/heading.md")["title"],
    "Emphasis and code alt & strong"
  );
  assert_eq!(
    document(&result, "docs/nested-heading.md")["title"],
    "Top heading"
  );
  subset(
    document(&result, "docs/guide.md"),
    &json!({"title":"Guide: decisions","status":"accepted","links":["😀.md"]}),
  );
  for (bytes, expected) in [
    ("500", vec!["😀.md"]),
    ("1000", vec!["😀.md", "b.md", "c.md", "docs/aliases.md"]),
    (
      "2000",
      vec![
        "😀.md",
        "b.md",
        "c.md",
        "docs/aliases.md",
        "docs/anchor.md",
        "docs/archive/old.md",
        "docs/block.md",
        "docs/duplicates.md",
        "docs/guide.md",
      ],
    ),
  ] {
    assert_eq!(paths(&p.ok(&["sources", "--max-bytes", bytes])), expected);
  }
  let first = p.ok(&["sources", "--limit", "1"]);
  let cursor = first["continuation"].as_str().unwrap();
  assert_eq!(
    paths(&p.ok(&["sources", "--limit", "1", "--cursor", cursor])),
    ["b.md"]
  );
  p.write("c.md", "# Changed\n");
  assert!(
    p.error(&["sources", "--cursor", cursor])["error"]["message"]
      .as_str()
      .unwrap()
      .contains("snapshot")
  );
}

/// Today's UTC date from the system, where a `date` command exists.
fn utc_date() -> Option<String> {
  let output = Command::new("date")
    .args(["-u", "+%Y-%m-%d"])
    .output()
    .ok()?;
  String::from_utf8(output.stdout).ok()
}
