---
title: "Heading IDs with a minimum Rust version (0.17.1)"
status: historical
created_at: 2026-12-01
archived_at: 2026-12-01
tags: [history, anchors, rust]
source: https://github.com/H1V35/hivex/blob/c592ef88f3c9bb413b2dafd9a118608b3ae979d7/skills/hivex/references/markdown.md
---

# Heading IDs with a minimum Rust version (0.17.1)

Up to 0.17.1, `Cargo.toml` declared `rust-version = "1.89"` and `rust-toolchain.toml` selected the `stable` channel. Heading IDs take their lowercase mappings from the standard library of the Rust that builds HiveX, and Rust 1.89 carries Unicode 16 tables, so an executable built with it does not lowercase the capital letters Unicode 17 added, such as those of Beria Erfe. The owner accepted that exception for 0.17.1 on 2026-12-01, for commit `934d79a`, in [#275](https://github.com/H1V35/hivex/pull/275#issuecomment-7322101903); the published executables were built with `stable` and did not have it.

In the same comment the owner asked for no minimum Rust version, with HiveX following the release he uses ([#276](https://github.com/H1V35/hivex/issues/276)). The [Rust quality standard](../../guidelines/rust-quality.md#maintained-baseline) records the exact pin that replaces the minimum version, and the [Markdown reference](../../../skills/hivex/references/markdown.md#make-relationships-explicit) keeps the rest of the heading ID rule. Only the qualification for builds with an older Rust is replaced.

## Original text

The heading ID paragraph of the Markdown reference, line 105 at the source revision, qualified its character data with this sentence:

> Character properties come from Unicode 18 data and lowercase mappings from the Rust standard library HiveX was built with, so a code point assigned after GitHub's Unicode version, or a recent capital letter in a build with an older Rust, may differ.
