use crate::support::Project;
use serde_json::json;
use std::fmt::Write;
use std::fs;

fn connected() -> Project {
  let project = Project::new();
  project.write("a.md","# A\n\n## Relationships\n- Depends on [B](b.md#policy): respect retention\n- Exception to [Local](#a): limited case\n");
  project.write(
    "b.md",
    "# B\n\n## Policy\nKeep pending work.\n\n## Other\nOther rule.\n",
  );
  project
}

#[test]
fn navigation_preserves_direction_ranges_and_works_without_graph_or_model() {
  let p = connected();
  p.write("c.md", "# C\n");
  p.write("b.md", "# B\n\n## Policy\nKeep pending work.\n\n## Other\nOther rule.\n\n## Relationships\n- Extends [C](c.md): limited addition\n");
  p.write(".hivex/knowledge.sqlite", "invalid sqlite must not be read");
  p.write(".hivex/graph.json", "invalid graph must not be read");
  let first = p.raw(&["relations", "a.md", "--direction", "outgoing"]);
  let second = p.raw(&["relations", "a.md", "--direction", "outgoing"]);
  assert!(first.status.success());
  assert_eq!(first.stdout, second.stdout);
  let output: serde_json::Value = serde_json::from_slice(&first.stdout).unwrap();
  assert_eq!(output["modelCalls"], 0);
  assert_eq!(output["relations"][0]["kind"], "depends-on");
  assert_eq!(output["relations"][0]["from"]["document"], "a.md");
  assert_eq!(output["relations"][0]["to"]["lineStart"], 3);
  assert_eq!(output["relations"][0]["to"]["lineEnd"], 5);
  let incoming = p.ok(&["relations", "b.md", "--direction", "incoming"]);
  assert_eq!(incoming["totalRelations"], 1);
  assert_eq!(incoming["relations"][0]["from"]["document"], "a.md");
  assert_eq!(incoming["relations"][0]["to"]["document"], "b.md");
  assert_eq!(incoming["relations"][0]["navigation"], "incoming");
  let both = p.ok(&["relations", "a.md"]);
  assert_eq!(both["totalRelations"], 2);
  assert_eq!(both["relations"][1]["navigation"], "self");
  assert_eq!(
    p.ok(&["relations", "a.md", "--direction", "outgoing"])["totalRelations"],
    2
  );
  assert_eq!(
    fs::read_to_string(p.path(".hivex/knowledge.sqlite")).unwrap(),
    "invalid sqlite must not be read"
  );
}

#[test]
fn explicit_anchors_take_the_following_section_wherever_they_sit_in_a_section() {
  let p = Project::new();
  p.write(
    "a.md",
    "# Guide\n\n## Child <a id=\"inline\"></a>\n<a id=\"right-after\"></a>\ntext\n\n<a id=\"after-text\"></a>\nmore\n\n## Next\nend\n",
  );
  p.write(
    "b.md",
    "# B\n\n## Relationships\n- Depends on [A](a.md#inline): inside the heading\n- Depends on [A](a.md#right-after): directly under the heading\n- Depends on [A](a.md#after-text): later in the section\n",
  );
  let output = p.ok(&["relations", "b.md", "--direction", "outgoing"]);
  let ranges: Vec<_> = output["relations"]
    .as_array()
    .unwrap()
    .iter()
    .map(|relation| {
      let to = &relation["to"];
      (
        to["anchor"].clone(),
        to["lineStart"].clone(),
        to["lineEnd"].clone(),
      )
    })
    .collect();
  assert_eq!(
    ranges,
    [
      (json!("inline"), json!(3), json!(9)),
      (json!("right-after"), json!(4), json!(11)),
      (json!("after-text"), json!(7), json!(11)),
    ]
  );
}

#[test]
fn malformed_declarations_and_ambiguous_anchors_are_diagnostics() {
  let p = connected();
  for entry in [
    "- Requires [B](b.md): reason",
    "- depends on [B](b.md): reason",
    "- **Depends on** [B](b.md): reason",
    "- Depends on [B](b.md): ",
    "- Depends on [B](b.md): [extra](a.md)",
    "free prose",
    "- Depends on [B](b.md): reason\n- Depends on [B](./b.md): reason",
    "- Depends on [B](b.md): reason\n## Relationships\n",
  ] {
    p.write("a.md", format!("# A\n## Relationships\n{entry}\n"));
    let error = p.error(&["relations", "a.md", "--direction", "outgoing"]);
    assert_eq!(error["error"]["code"], "INVALID_RELATION");
  }
  p.write(
    "a.md",
    "## Relationships\n- Depends on [B](b.md#policy): reason\n",
  );
  // A marker after the last heading takes its section, so it repeats that heading's ID; the
  // anchor starts at the marker.
  p.write("b.md", "# B\n## Policy\n<a id=\"policy\"></a>\n");
  let to = &p.ok(&["relations", "a.md", "--direction", "outgoing"])["relations"][0]["to"];
  assert_eq!((&to["lineStart"], &to["lineEnd"]), (&json!(3), &json!(3)));
  // A second such marker repeats the first, on its own line.
  p.write(
    "b.md",
    "# B\n## Policy\n<a id=\"policy\"></a>\n<a id=\"policy\"></a>\n",
  );
  let error = &p.error(&["relations", "a.md", "--direction", "outgoing"])["error"];
  let anchor = &error["details"]["targetDetails"];
  assert_eq!(
    (&error["code"], &anchor["firstLine"], &anchor["line"]),
    (&json!("AMBIGUOUS_ANCHOR"), &json!(3), &json!(4))
  );
  let check = p.raw(&["check", "--source", "b.md"]);
  let check: serde_json::Value = serde_json::from_slice(&check.stdout).unwrap();
  let finding = &check["findings"][0];
  assert_eq!(
    (
      &check["totalFindings"],
      &finding["line"],
      &finding["details"]["firstLine"]
    ),
    (&json!(1), &json!(4), &json!(3))
  );
  p.write("b.md", "# B\n## Policy\n<a id=\"policy\"></a>\n## Other\n");
  assert_eq!(
    p.error(&["relations", "a.md", "--direction", "outgoing"])["error"]["code"],
    "AMBIGUOUS_ANCHOR"
  );
  p.write("b.md", "## Policy\nFirst\n## Policy\nSecond\n");
  p.write(
    "a.md",
    "## Relationships\n- Depends on [B](b.md#policy-1): reason\n",
  );
  assert_eq!(
    p.ok(&["relations", "a.md", "--direction", "outgoing"])["relations"][0]["to"]["lineStart"],
    3
  );
  p.write(
    "a.md",
    "## **Relationships**\n- Depends on [B](b.md): reason\n",
  );
  assert_eq!(
    p.error(&["relations", "a.md", "--direction", "outgoing"])["error"]["details"]["line"],
    1
  );
}

/// A marker that repeats another heading's ID on line 6 makes only `#policy` ambiguous.
const REPEATED_POLICY: &str =
  "# Rules\n\n## Policy\nFirst.\n\n<a id=\"policy\"></a>\n## Other\nSecond.\n\n## Tests\nThird.\n";

#[test]
fn a_repeated_anchor_id_affects_only_links_to_it_and_check_locates_it_in_its_document() {
  let p = Project::new();
  p.write("rules.md", REPEATED_POLICY);
  p.write(
    "a.md",
    "# A\n\n## Relationships\n- Depends on [Tests](rules.md#tests): another section\n",
  );
  let output = p.ok(&["relations", "a.md", "--direction", "outgoing"]);
  assert_eq!(output["relations"][0]["to"]["lineStart"], 10);
  let check = p.raw(&["check"]);
  assert_eq!(check.status.code(), Some(1));
  let check: serde_json::Value = serde_json::from_slice(&check.stdout).unwrap();
  assert_eq!(check["totalFindings"], 1);
  let finding = &check["findings"][0];
  assert_eq!(
    (&finding["document"], &finding["line"], &finding["code"]),
    (&json!("rules.md"), &json!(6), &json!("AMBIGUOUS_ANCHOR"))
  );
  assert_eq!(finding["details"]["firstLine"], 3);
  p.write(
    "a.md",
    "# A\n\n## Relationships\n- Depends on [Policy](rules.md#policy): the repeated ID\n",
  );
  assert_eq!(
    p.error(&["relations", "a.md", "--direction", "outgoing"])["error"]["code"],
    "AMBIGUOUS_ANCHOR"
  );
}

#[test]
fn another_sources_unresolved_declarations_warn_once_and_are_check_findings() {
  let p = Project::new();
  p.write("rules.md", format!("{REPEATED_POLICY}Retention needle.\n"));
  p.write(
    "broken.md",
    "# Broken\n\n## Relationships\n- Depends on [Policy](rules.md#policy): ambiguous anchor\n- Depends on [Gone](rules.md#gone): missing anchor\n- Depends on [Missing](missing.md): missing target\n- Depends on [Rules](rules.md): resolves\n",
  );
  p.write("other.md", "# Other\n");
  let unresolved = |output: &serde_json::Value| {
    assert_eq!(output["status"], "partial");
    assert_eq!(output["coverage"], "partial");
    assert_eq!(
      output["warnings"],
      json!([{"path": "broken.md", "message": "Unresolved relations: 3, the first on line 4 (Document contains a duplicate anchor); check --source broken.md locates each"}])
    );
  };
  let unrelated = p.ok(&["relations", "other.md"]);
  assert_eq!(unrelated["totalRelations"], 0);
  unresolved(&unrelated);
  let incoming = p.ok(&["relations", "rules.md", "--direction", "incoming"]);
  assert_eq!(incoming["relations"][0]["from"]["lineStart"], 7);
  assert_eq!(incoming["totalRelations"], 1);
  unresolved(&incoming);
  let located = p.ok(&["search", "needle", "--locate"]);
  assert_eq!(located["matches"][0]["document"], "rules.md");
  assert_eq!(
    located["matches"][0]["relations"]["incoming"],
    json!(["depends-on"])
  );
  unresolved(&located);
  // The queried document's own declaration is still a located error.
  assert_eq!(
    p.error(&["relations", "broken.md"])["error"]["details"]["line"],
    4
  );
  let check = p.raw(&["check", "--source", "broken.md"]);
  assert_eq!(check.status.code(), Some(1));
  let check: serde_json::Value = serde_json::from_slice(&check.stdout).unwrap();
  // Each failed link once, as a located finding.
  let located: Vec<_> = check["findings"]
    .as_array()
    .unwrap()
    .iter()
    .map(|finding| &finding["line"])
    .collect();
  assert_eq!(located, [4, 5, 6]);
}

#[test]
fn check_locates_each_unresolved_declaration_once_up_to_the_declaration_limit() {
  let p = Project::new();
  let mut broken = String::from("# Broken\n\n## Relationships\n");
  for index in 0..2048 {
    writeln!(broken, "- Depends on [Moved](moved-{index}.md): moved away").unwrap();
  }
  p.write("broken.md", broken);
  let mut lines = Vec::new();
  let mut cursor: Option<String> = None;
  loop {
    let mut args = vec![
      "check",
      "--source",
      "broken.md",
      "--limit",
      "2048",
      "--max-bytes",
      "65536",
    ];
    if let Some(cursor) = &cursor {
      args.extend(["--cursor", cursor.as_str()]);
    }
    let page = p.raw(&args);
    assert_eq!(page.status.code(), Some(1));
    let page: serde_json::Value = serde_json::from_slice(&page.stdout).unwrap();
    assert_eq!(page["totalFindings"], 2048);
    for finding in page["findings"].as_array().unwrap() {
      lines.push(finding["line"].as_u64().unwrap());
    }
    let Some(next) = page["continuation"].as_str() else {
      break;
    };
    cursor = Some(next.to_owned());
  }
  assert_eq!(lines, (4..4 + 2048).collect::<Vec<u64>>());
}

#[test]
fn many_unresolved_declarations_still_fit_the_response() {
  let p = Project::new();
  let mut broken = String::from("# Broken\n\n## Relationships\n");
  for index in 0..600 {
    writeln!(broken, "- Depends on [Moved](moved-{index}.md): moved away").unwrap();
  }
  p.write("broken.md", broken);
  p.write("other.md", "# Other\nRetention needle.\n");
  let expected = json!([{"path": "broken.md", "message": "Unresolved relations: 600, the first on line 4 (Relation target is not a selected Markdown source); check --source broken.md locates each"}]);
  assert_eq!(p.ok(&["relations", "other.md"])["warnings"], expected);
  let located = p.ok(&["search", "needle", "--locate"]);
  assert_eq!(located["matches"][0]["document"], "other.md");
  assert_eq!(located["warnings"], expected);

  // One target broken in each of 600 documents: after the result, a warning for each document while
  // they fit, in order, and one that counts the rest; at 1200 bytes the result still comes first.
  let p = Project::new();
  p.write("target.md", "# Target\n");
  p.write(
    "other.md",
    "# Other\nRetention needle.\n\n## Relationships\n- Depends on [Target](target.md): resolves\n",
  );
  for index in 0..600 {
    p.write(
      &format!("broken-{index:03}.md"),
      "# Broken\n\n## Relationships\n- Depends on [Moved](moved.md): moved away\n",
    );
  }
  for max_bytes in ["16384", "1200"] {
    for (args, key) in [
      (&["relations", "other.md"][..], "relations"),
      (&["search", "needle", "--locate"], "matches"),
    ] {
      let (response, bytes) = measured(&p, &[args, &["--max-bytes", max_bytes]].concat());
      assert!(bytes <= max_bytes.parse().unwrap(), "{args:?}");
      assert_eq!(response[key].as_array().unwrap().len(), 1, "{args:?}");
      let warnings = response["warnings"].as_array().unwrap();
      let (summary, detailed) = warnings.split_last().unwrap();
      for (index, warning) in detailed.iter().enumerate() {
        assert_eq!(
          warning,
          &moved(&format!("broken-{index:03}.md")),
          "{args:?}"
        );
      }
      assert_eq!(summary, &left(600 - detailed.len()), "{args:?}");
    }
  }
  let located = p.ok(&["search", "needle", "--locate"]);
  assert_eq!(located["matches"][0]["document"], "other.md");
  assert_eq!(
    located["matches"][0]["relations"]["outgoing"],
    json!(["depends-on"])
  );
}

/// The warning for the broken declaration on line 4 of `path`.
fn moved(path: &str) -> serde_json::Value {
  json!({"path": path, "message": format!("Unresolved relations: 1, the first on line 4 (Relation target is not a selected Markdown source); check --source {path} locates each")})
}

/// The warning that counts `sources` more sources with one broken declaration each.
fn left(sources: usize) -> serde_json::Value {
  json!({"path": ".", "message": format!("Unresolved relations: {sources} in {sources} more sources; check locates each, with --historical in archived sources")})
}

/// A successful response and its bytes, as `--max-bytes` measures them.
fn measured(p: &Project, args: &[&str]) -> (serde_json::Value, usize) {
  let output = p.raw(args);
  assert!(output.status.success(), "{args:?}");
  let bytes = output.stdout.strip_suffix(b"\n").unwrap().len();
  (serde_json::from_slice(&output.stdout).unwrap(), bytes)
}

#[test]
fn warnings_take_only_the_room_the_results_leave() {
  // A 13 KiB first result and four warnings from 436-byte paths (#280, Codex round 4).
  let p = Project::new();
  p.write("target.md", "# Target\n");
  p.write(
    "other.md",
    format!(
      "# Other\n\n## Relationships\n- Depends on [Target](target.md): needle {}\n",
      "x".repeat(13 * 1024)
    ),
  );
  let paths: Vec<_> = (0..4)
    .map(|index| {
      let file = format!("broken-{index}-{}.md", "c".repeat(22));
      format!("{}/{}/{file}", "a".repeat(200), "b".repeat(200))
    })
    .collect();
  for path in &paths {
    assert_eq!(path.len(), 436);
    p.write(
      path,
      "# Broken\n\n## Relationships\n- Depends on [Moved](moved.md): moved away\n",
    );
  }
  let detailed: Vec<_> = paths.iter().map(|path| moved(path)).collect();
  for (args, key) in [
    (&["relations", "other.md"][..], "relations"),
    (&["search", "needle", "--locate"], "matches"),
  ] {
    let page = |max_bytes: usize| {
      let (response, bytes) = measured(
        &p,
        &[args, &["--max-bytes", &max_bytes.to_string()]].concat(),
      );
      assert!(bytes <= max_bytes, "{args:?}");
      assert_eq!(response[key].as_array().unwrap().len(), 1, "{args:?}");
      (response, bytes)
    };
    // By default, 2247 bytes remain after the 14137-byte result: two warnings and the count of the
    // other two.
    let (response, bytes) = page(16_384);
    assert_eq!(
      response["warnings"],
      json!([detailed[0], detailed[1], left(2)]),
      "{args:?}"
    );
    // The four warnings, brackets and commas included, fit exactly or give way to the count.
    let (all, exact) = page(65_536);
    assert_eq!(all["warnings"], json!(detailed), "{args:?}");
    assert_eq!(page(exact).0, all, "{args:?}");
    let below = page(exact - 1).0;
    assert_eq!(
      below["warnings"],
      json!([detailed[0], detailed[1], detailed[2], left(1)]),
      "{args:?}"
    );
    // Without room even for the count, the result still comes alone, with partial coverage.
    let alone = bytes - response["warnings"].to_string().len() + "[]".len();
    let (response, _) = page(alone);
    assert_eq!(
      (
        &response["warnings"],
        &response["status"],
        &response["coverage"]
      ),
      (&json!([]), &json!("partial"), &json!("partial")),
      "{args:?}"
    );
    let counted = page(alone + left(4).to_string().len()).0;
    assert_eq!(counted["warnings"], json!([left(4)]), "{args:?}");
    let error = p.error(&[args, &["--max-bytes", &(alone - 1).to_string()]].concat());
    assert_eq!(error["error"]["code"], "OUTPUT_LIMIT", "{args:?}");
  }
}

#[test]
fn malformed_or_duplicate_declarations_are_errors_whether_or_not_their_target_resolves() {
  let p = Project::new();
  p.write("other.md", "# Other\nRetention needle.\n");
  for (entries, line) in [
    (
      "- Depends on [Missing](missing.md#%FF): invalid fragment\n",
      4,
    ),
    ("- Depends on [Other](other.md#%FF): invalid fragment\n", 4),
    (
      "- Depends on [Missing](missing.md): twice\n- Depends on [Missing](./missing.md): twice\n",
      5,
    ),
  ] {
    p.write(
      "broken.md",
      format!("# Broken\n\n## Relationships\n{entries}"),
    );
    // The queried document's first missing target does not hide a later duplicate entry either.
    for query in [
      &["relations", "other.md"][..],
      &["search", "needle", "--locate"],
      &["relations", "broken.md"],
    ] {
      let error = &p.error(query)["error"];
      assert_eq!(error["code"], "INVALID_RELATION", "{entries}");
      let mut fields: Vec<_> = error["details"].as_object().unwrap().keys().collect();
      fields.sort();
      assert_eq!(fields, ["document", "line", "version"], "{entries}");
      assert_eq!(
        (&error["details"]["document"], &error["details"]["line"]),
        (&json!("broken.md"), &json!(line))
      );
    }
    // check reports that error once, beside the findings of the links that do not resolve.
    let message = &p.error(&["relations", "broken.md"])["error"]["message"];
    let check = p.raw(&["check", "--source", "broken.md"]);
    let check: serde_json::Value = serde_json::from_slice(&check.stdout).unwrap();
    let findings = check["findings"].as_array().unwrap();
    let same = findings
      .iter()
      .filter(|finding| &finding["message"] == message);
    assert_eq!(same.count(), 1, "{entries}");
  }
}

#[test]
fn targets_do_not_escape_selection_and_history_is_explicit() {
  let p = connected();
  for target in [
    "../outside.md",
    "https://example.test/a.md",
    "b.md#missing",
    "b.md?query",
    "%2Fetc/a.md",
  ] {
    p.write(
      "a.md",
      format!("## Relationships\n- Depends on [Target]({target}): reason\n"),
    );
    let error = p.error(&["relations", "a.md", "--direction", "outgoing"]);
    assert_eq!(error["error"]["code"], "INVALID_RELATION");
    assert_eq!(error["error"]["details"]["document"], "a.md");
    assert_eq!(error["error"]["details"]["line"], 2);
  }
  p.write(
    "history/old.md",
    "# Old\n\n## Relationships\n- Implements [B](../b.md): legacy case\n",
  );
  p.json(
    "hivex.json",
    &json!({"include":["*.md"],"archive":["history/*.md"]}),
  );
  p.write(
    "a.md",
    "## Relationships\n- Supersedes [Old](history/old.md): replaced scope\n",
  );
  let current = p.ok(&["relations", "a.md", "--direction", "outgoing"]);
  assert_eq!(current["relations"][0]["to"]["historical"], true);
  assert_eq!(
    p.ok(&["relations", "b.md", "--direction", "incoming"])["totalRelations"],
    0
  );
  assert_eq!(
    p.ok(&["relations", "history/old.md", "--direction", "outgoing"])["totalRelations"],
    1
  );
  p.json(
    "hivex.json",
    &json!({"include":["*.md"],"exclude":["b.md"]}),
  );
  p.write("a.md", "## Relationships\n- Depends on [B](b.md): reason\n");
  assert_eq!(
    p.error(&["relations", "a.md", "--direction", "outgoing"])["error"]["code"],
    "INVALID_RELATION"
  );
}

#[test]
fn pagination_binds_sources_options_and_whole_json_bytes() {
  let p = connected();
  let page = p.ok(&[
    "relations",
    "a.md",
    "--direction",
    "outgoing",
    "--limit",
    "1",
  ]);
  let cursor = page["continuation"].as_str().unwrap();
  let next = p.ok(&[
    "relations",
    "a.md",
    "--direction",
    "outgoing",
    "--limit",
    "1",
    "--cursor",
    cursor,
  ]);
  assert_eq!(next["relations"][0]["kind"], "exception-to");
  let full = p.raw(&["relations", "a.md", "--direction", "outgoing"]);
  let bytes = full
    .stdout
    .strip_suffix(b"\n")
    .unwrap_or(&full.stdout)
    .len();
  let exact = bytes.to_string();
  let below = (bytes - 1).to_string();
  let exact_page = p.raw(&[
    "relations",
    "a.md",
    "--direction",
    "outgoing",
    "--max-bytes",
    &exact,
  ]);
  assert!(exact_page.status.success());
  assert_eq!(exact_page.stdout, full.stdout);
  let bounded_page = p.raw(&[
    "relations",
    "a.md",
    "--direction",
    "outgoing",
    "--max-bytes",
    &below,
  ]);
  assert!(bounded_page.status.success());
  assert!(bounded_page.stdout.len() - 1 < bytes);
  let bounded: serde_json::Value = serde_json::from_slice(&bounded_page.stdout).unwrap();
  assert_eq!(bounded["relations"].as_array().unwrap().len(), 1);
  assert!(bounded["continuation"].is_string());
  for options in [
    ["--direction", "incoming"],
    ["--limit", "2"],
    ["--max-bytes", "65536"],
  ] {
    let mut args = vec![
      "relations",
      "a.md",
      "--direction",
      "outgoing",
      "--limit",
      "1",
      "--cursor",
      cursor,
    ];
    if let Some(index) = args.iter().position(|argument| *argument == options[0]) {
      args[index + 1] = options[1];
    } else {
      args.extend(options);
    }
    assert_eq!(p.error(&args)["error"]["code"], "INVALID_CURSOR");
  }
  p.write("b.md", "# B\n## Policy\nChanged\n");
  assert_eq!(
    p.error(&[
      "relations",
      "a.md",
      "--direction",
      "outgoing",
      "--limit",
      "1",
      "--cursor",
      cursor
    ])["error"]["code"],
    "INVALID_CURSOR"
  );
  assert_eq!(
    p.error(&[
      "relations",
      "a.md",
      "--direction",
      "outgoing",
      "--max-bytes",
      "1"
    ])["error"]["code"],
    "OUTPUT_LIMIT"
  );
}

// Symbolic links need extra privileges on Windows.
#[cfg(unix)]
#[test]
fn omitted_sources_and_symlinks_never_claim_complete_navigation() {
  let p = connected();
  p.write("invalid.md", [0xff]);
  let response = p.ok(&["relations", "a.md", "--direction", "outgoing"]);
  assert_eq!(response["status"], "partial");
  assert_eq!(response["coverage"], "partial");
  assert_eq!(response["warnings"][0]["path"], "invalid.md");
  std::os::unix::fs::symlink(p.path("b.md"), p.path("alias.md")).unwrap();
  p.write(
    "a.md",
    "## Relationships\n- Depends on [Alias](alias.md): reason\n",
  );
  assert_eq!(
    p.error(&["relations", "a.md", "--direction", "outgoing"])["error"]["code"],
    "INVALID_RELATION"
  );
}

#[test]
fn comments_and_raw_html_text_do_not_create_destination_anchors() {
  let p = connected();
  p.write(
    "a.md",
    "## Relationships\n- Depends on [B](b.md#phantom): reason\n",
  );
  for hidden in [
    "<!-- <a id=\"phantom\"></a> -->",
    "<script>\n<a id=\"phantom\"></a>\n</script>",
    "<script>\n</scripture><a id=\"phantom\"></a>\n</script>",
    "<style>\n<a id=\"phantom\"></a>\n</style>",
    "<textarea><a id=\"phantom\"></a></textarea>",
    "<div title='<fake> <a id=\"phantom\"></a>'></div>",
  ] {
    p.write("b.md", format!("# B\n{hidden}\n\n<a id=\"real\"></a>\n"));
    assert_eq!(
      p.error(&["relations", "a.md", "--direction", "outgoing"])["error"]["code"],
      "INVALID_RELATION"
    );
    p.write(
      "a.md",
      "## Relationships\n- Depends on [B](b.md#real): reason\n",
    );
    assert_eq!(
      p.ok(&["relations", "a.md", "--direction", "outgoing"])["relations"][0]["to"]["anchor"],
      "real"
    );
    p.write(
      "a.md",
      "## Relationships\n- Depends on [B](b.md#phantom): reason\n",
    );
  }
  p.write(
    "a.md",
    "## Relationships\n- Depends on [B](b.md#real): reason\n",
  );
  for newline in ["\n", "\r\n"] {
    p.write(
      "b.md",
      "<script>\n</script\n>\n<a id=\"real\"></a>\n".replace('\n', newline),
    );
    assert_eq!(
      p.ok(&["relations", "a.md", "--direction", "outgoing"])["relations"][0]["to"]["anchor"],
      "real"
    );
  }
}

#[test]
fn excessive_declarations_fail_explicitly_before_result_materialization() {
  let p = connected();
  let mut entries = String::new();
  for i in 0..2049 {
    writeln!(entries, "- Depends on [B](b.md): scope {i}").unwrap();
  }
  p.write("a.md", format!("## Relationships\n{entries}"));
  let error = p.error(&[
    "relations",
    "a.md",
    "--direction",
    "outgoing",
    "--limit",
    "1",
  ]);
  assert_eq!(error["error"]["code"], "RELATION_LIMIT");
  assert_eq!(error["error"]["details"]["line"], 2050);
  let first = entries.lines().take(1025).collect::<Vec<_>>().join("\n");
  let second = entries.lines().skip(1025).collect::<Vec<_>>().join("\n");
  p.write("a.md", format!("## Relationships\n{first}\n"));
  p.write("c.md", format!("## Relationships\n{second}\n"));
  assert_eq!(
    p.error(&[
      "relations",
      "b.md",
      "--direction",
      "incoming",
      "--limit",
      "1"
    ])["error"]["code"],
    "RELATION_LIMIT"
  );
}
