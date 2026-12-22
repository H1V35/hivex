---
title: Rust quality and readability
status: accepted
created_at: 2026-09-17
updated_at: 2026-12-22
tags: [rust, quality]
---

# Rust quality and readability

The owner approved this Rust standard in [#115](https://github.com/H1V35/hivex/issues/115). It extends a broad, maintained third-party baseline with project preferences. It applies to runtime code, development utilities and tests. Preserve behavior and readable responsibilities when refactoring; do not split functions, invent interfaces or weaken rules merely to change a metric.

## Maintained baseline

Use stable Rust, rustfmt and Clippy. HiveX follows the Rust release the owner uses as he updates it, and `Cargo.toml` declares no minimum Rust version: the repository is public, but only he uses it (owner, 2026-12-01, [#276](https://github.com/H1V35/hivex/issues/276)). `rust-toolchain.toml` pins that exact stable release, not the `stable` channel, so local builds, CI on every platform and the release executables use one compiler, whose standard library also supplies the lowercase mappings of heading IDs. When the owner updates his Rust, one pull request changes that `channel` and passes `quality` on the three platforms. The [archived 0.17.1 exception](../archive/references/markdown-heading-ids-0.17.1.md) records the minimum version this replaces. `rustfmt.toml` selects two spaces, no hard tabs and a 100-column target. Rustfmt may retain long literals and macro input; the width is its formatting target, not a separate byte-length prohibition. Nightly formatting options are unnecessary.

`Cargo.toml` enables Clippy `all` and `pedantic` with lower group priority, so individual decisions remain explicit. CI denies warnings. All pedantic rules retain their defaults, including the 100-line function guideline; there are no lint suppressions or pedantic exclusions introduced for this adoption. The individual restriction lints `dbg_macro`, `todo` and `unimplemented` prevent leftover diagnostics and unfinished code. `redundant_else` is explicitly named to document the early-return preference (it already belongs to pedantic). Do not enable the entire `restriction` or `nursery` group. `clippy.toml` refuses `std::thread::sleep` through `disallowed-methods`, as the foundation's [rule against fixed waits](../../skills/hivex/assets/project/docs/guidelines/engineering.md#no-fixed-waits) asks of tests; in production code only the wait for a host CLI's exit pauses, because nothing signals the exit of a host that closed its output and keeps running ([#300](https://github.com/H1V35/hivex/issues/300)). A poll for a condition nothing signals keeps its pause with an `#[expect]` that gives its reason.

Consult the [Clippy lint catalogue](https://rust-lang.github.io/rust-clippy/stable/index.html) and [configuration reference](https://doc.rust-lang.org/clippy/lint_configuration.html) when updating the toolchain. Assess new diagnostics by their meaning before changing project policy. Do not add `allow`/`expect` annotations or raise thresholds just to obtain a passing run.

## Parameters and flow

Functions and methods have at most four parameters, including the receiver (`self`, `&self`, etc.). `too-many-arguments-threshold = 4` configures Clippy. Clippy checks ordinary functions, inherent methods and trait declarations, but exempts trait implementations and non-Rust ABI functions. The syntax gate also checks source function/method signatures, including trait implementations, default methods and closure inputs. Foreign function declarations without a Rust body are external ABI contracts, not implementation functions; they are excluded from this source limit and from complexity measurement. Closure captures are environment, not explicit parameters.

Prefer early returns, `?`, `let-else` and meaningful `match` expressions. No `else if` chains are allowed. `redundant_else` covers an unnecessary else after diverging flow; it does not enforce this full preference. The syntax gate detects chains in expressions and written macro tokens while ignoring comments and string literals. An ordinary `else` remains useful for two-way value selection. Do not replace a clear decision with artificial dispatch abstractions.

Allow at most three nested blocks inside a function or block-bodied closure, excluding its body block. Each function/closure starts its own count; `impl`, traits and inline module containers do not consume this allowance. Explicit inner scope blocks count too. The syntax gate enforces this definition. An expression-bodied closure uses an implicit body boundary, so omitting outer braces cannot grant an extra nesting level.

Clippy's `excessive_nesting` counts the function body and enclosing `impl`, trait and inline module blocks; out-of-line modules reset its count. Its threshold is therefore five total syntactic levels as a supplementary check, not a claim that its number means three body levels. Deep inline containers can make it stricter than the function-local check. This explicit configuration preserves the three-level project rule without moving methods out of their type solely to avoid container counting.

## Complexity and analyzer scope

`cargo test --locked --test quality` enforces a cognitive maximum of 15 and a cyclomatic maximum of 20. Equality passes. It visits Rust files in `src`, `tools` and `tests`, including test code and inactive conditional-compilation branches. It fails on unreadable files, invalid Rust syntax, a Mozilla parse error, absent function metrics, non-finite scores or a threshold violation. Diagnostics identify the file and original source line. At least one implementation function must be measured.

Use Mozilla [rust-code-analysis](https://github.com/mozilla/rust-code-analysis), pinned to the published crate `0.0.25`, rather than another handwritten complexity algorithm. The library is MPL-2.0, published from Mozilla's repository revision `57ab3973b53e7bf392d925cd5e6c6e889b8c22c0`. Its lockfile dependencies include Tree-sitter 0.20.9 and the Rust grammar 0.20.3, other language grammars, numeric, graph, serialization and filesystem utilities. These are development dependencies. 0.0.25, its latest release, pins Tree-sitter and the grammars it uses exactly, so they stay on 0.20. The Rust grammar's broad Tree-sitter dependency (`>= 0.20`) must resolve to the compatible 0.20.9 API; `--locked` prevents an accidental incompatible resolution. An update that resolves that requirement again, such as a plain `cargo update` or `cargo update -p tree-sitter`, adds the newest Tree-sitter with `tree-sitter-language` and `streaming-iterator`, and the analyzer then fails to compile. Update other packages by name, check that `Cargo.lock` keeps a single `tree-sitter`, and restore it with `cargo update -p tree-sitter@<added version> --precise 0.20.9` ([#288](https://github.com/H1V35/hivex/issues/288)). No JavaScript/Bun development runtime or analyzer executable is installed.

The published grammar cannot parse some valid modern Rust at file scope, including `unsafe extern`. The evaluated upstream revision `37e5d83c056c8cbf827223d5814a93c5218df1a9` also failed this syntax and fetched large unrelated test-repository submodules through Cargo. It is not used. Instead, `syn` validates the entire original Rust file and locates original function/method source spans using `proc-macro2`. Mozilla parses those unmodified spans. Standalone initializer closures receive only a `const` item wrapper, without rewriting their expression or control flow. An unsupported function body still fails, so a grammar limitation cannot silently become an approved result. Avoid misleading identifiers or use equivalent standard Rust forms where a parser ambiguity is demonstrated; do not transform control flow solely for the analyzer. The gates use `syn` 3 since 2026-10-19 ([#203](https://github.com/H1V35/hivex/pull/203)). Its breaking change relevant to them moves match guards into `Pat::Guard`; the gates reach guards through `syn`'s default visitor, and representative cases verify a prohibited domain path, an `else if` chain and excessive nesting inside a guard.

Mozilla reports functions, methods and closures as function spaces. The gate uses each space's local `cognitive()` and `cyclomatic()` score and recurses into child spaces. It does not use file totals, maxima or averages as per-function scores. Nested closures retain Mozilla's lexical nesting contribution; measuring them separately is not a redefinition of that algorithm. Representative tests cover ordinary functions, methods, default trait methods, nested and initializer closures, inclusive thresholds, over-limit functions and malformed input.

These are source metrics under [Mozilla's metric definitions](https://mozilla.github.io/rust-code-analysis/metrics.html), not metrics of expanded or optimized compiler output. Mozilla does not expand macros: functions, closures and control flow inside opaque macro input are not claimed as measured function spaces. Keep substantial executable macro arguments in ordinary Rust functions or local expressions and review generated behavior. The syntax and dependency gates inspect written macro tokens for their specific rules, but do not expand procedural/declarative macros. Cargo check and Clippy remain required for compiler validation. Clippy's experimental `cognitive_complexity` is not an equivalent substitute.

## Domain boundaries

The [domain decision](../adr/0013-domain-modules-and-execution-integrations.md) remains a modular monolith, without hexagonal layers or empty interfaces. Production submodules are private. Each domain root reexports the concrete types and operations its consumers need; callers do not reach into another domain's storage, parser, protocol or other implementation files.

The following direct dependencies are allowed in addition to a domain's own modules and the shared `error`/`compatibility` utilities:

| Consumer | Permitted domains |
| --- | --- |
| documents, foundation, hook | none |
| CLI and binary entry point | documents, foundation, hook |

Documents own ephemeral SQLite retrieval alongside parsing and authored navigation. Foundation owns safe initialization and updates, including ponytail plugin installation. Hook owns the `hivex hook` answers, the user's record of the times it could not apply the rule, and reads whether host settings register it. None imports CLI or another domain.

`cargo test --locked --test architecture` follows production module declarations from `src/main.rs`, checks imports and qualified paths (including relative paths and written macro tokens), and requires private submodules. Root aliases/glob imports and custom production `#[path]` redirection are rejected because they would obscure the dependency boundary. Normal local aliases remain usable: their imports establish the dependency and Rust privacy protects the exposed interface. Explicit test-only modules/functions are excluded from dependency checks; their behavior and source quality are still verified. The gate is a source policy check, not a compiler name-resolution engine or a security sandbox for arbitrary macro expansion.

## Dependencies

`Cargo.toml` pins each direct dependency, development ones included, to the exact version the lockfile resolves, as the [engineering guideline](engineering.md#development-and-verification) requires. The current dependencies were admitted before the foundation's [dependency admission](../../skills/hivex/assets/project/docs/guidelines/engineering.md#new-dependencies) applied to HiveX (owner, 2026-12-10): their maintainers, release age and provenance were not reassessed. That exception covers only the dependencies present on 2026-12-10; a new one, or a transitive one an update brings, passes the rule.

Code they run at build time for the four release targets, from `cargo metadata` on 2026-12-22, is accepted with the crates HiveX chose for each purpose:

- `libsqlite3-sys` compiles and links SQLite's C source with `cc`, which finds the MSVC tools on Windows with `find-msvc-tools`, because `rusqlite`'s `bundled` feature gives every platform the same SQLite without a system library; with `bundled_bindings` its bindings are prebuilt and no `bindgen` runs.
- The build scripts of `libc`, `num-traits`, `proc-macro2`, `quote`, `zmij`, `icu_collator_data`, `icu_locale_fallback_data`, `icu_normalizer_data` and `icu_properties_data` only detect the compiler or set `cfg` flags. Those of `serde`, `serde_core` and `serde_json` do the same and also write Rust source from a template of their own, with a module named after their patch version. That of `cpufeatures`, which `sha2` uses to choose its CPU instructions, runs the project's own `rustc --print target-features` and writes a macro with the features that compiler does not know. `pulldown-cmark`'s does nothing without its `gen-tests` feature, which HiveX does not enable.
- The proc-macros `serde_derive`, for `serde`'s `derive`, and `displaydoc`, `yoke-derive`, `zerofrom-derive` and `zerovec-derive`, which the ICU crates use, including those behind `url`.
- For development only, and none of it reaches the release executable:
  - `rust-code-analysis`, the source-quality analyzer, parses with Tree-sitter, so `tree-sitter` and its grammars compile their C parsers with `cc`: `tree-sitter-ccomment`, `tree-sitter-cpp`, `tree-sitter-java`, `tree-sitter-javascript`, `tree-sitter-mozcpp`, `tree-sitter-mozjs`, `tree-sitter-preproc`, `tree-sitter-python`, `tree-sitter-rust` and `tree-sitter-typescript`. Four of them, `ccomment`, `mozcpp`, `preproc` and `python`, also compile a C++ scanner. The analyzer also brings the `num-derive` proc-macro and the `cfg` build scripts of `crossbeam-deque`, `crossbeam-epoch`, `crossbeam-utils` and `syn` 1.
  - `uuid` brings `getrandom`, whose build script sets `cfg` flags.

`globset` 0.4.22 changes what a `hivex.json` pattern selects under the `literal_separator` that `src/documents/selection.rs` sets, as the [guide](../guide.md#select-sources) states. The owner accepted that change to source selection (owner, 2026-12-10, [#288](https://github.com/H1V35/hivex/issues/288#issuecomment-7570889042)), and the glob contract in `tests/contracts/documents.rs` covers it.

## Local and CI verification

```sh
cargo fmt --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --test quality --test architecture
cargo test --locked
```

The Quality workflow runs these gates on GitHub-hosted macOS, Linux and Windows runners, with the CLI contracts run against the release executable. Neither gate makes model calls. The analyzer, syntax libraries and development utility are not distributed. Release license notices follow only normal/build dependency edges, excluding development-only analyzers. `num-traits`, already present transitively, is an explicit runtime dependency for checked numeric conversions; compatible Markdown numeric metadata remains protected by source contracts. `granit-parser` stays on 2.1, pinned at `=2.1.0`: 2.2 accepts under-indented or tab-indented quoted continuations by default, and its `strict_indentation` is stricter than 2.1 elsewhere. The metadata contract in `tests/contracts/validation.rs` accepts an indented continuation and rejects the other two; raise the requirement only when that contract still passes. 3.0 also changes the shape of the `Event` and `ScalarStyle` variants HiveX matches, so moving to it means migrating `src/documents/markdown.rs` and `metadata.rs` as well; it stays pending ([#288](https://github.com/H1V35/hivex/issues/288)).

Changes to rules, parser versions or the dependency matrix require updating this authority and representative positive/negative cases.
