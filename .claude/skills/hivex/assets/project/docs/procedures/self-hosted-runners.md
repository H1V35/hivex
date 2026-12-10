---
title: "Self-hosted runner pool"
status: draft
created_at: 2026-10-03
updated_at: 2026-12-10
tags: [ci, runner, security]
---

# Self-hosted runner pool

Apply this procedure only when the project runs GitHub Actions on self-hosted runners; otherwise replace its content with where and how the project's CI runs, since `hivex init` recreates a missing file. Use self-hosted runners only for private repositories and repository-owned branches. Public repositories and fork pull requests run on GitHub-hosted runners: a persistent personal machine must not execute untrusted code.

## Size the pool

Each runner executes one job at a time, so a single runner queues every other job. Register a pool, four by default, sized to the machine and to other projects' runners on it. Give each runner a distinct name, its own directory and its own launchd service, and the same routing label used by the workflows. Runner names are unique per repository.

## Install each runner

Download the official runner release, verify its checksum, and register each runner with a short-lived token, its name and the routing label. Never commit registration credentials. Before installing the service:

- Set a private `HOME` by adding `HOME=<runner directory>/home` to the runner's `.env`. Setup actions such as `setup-bun` or rustup install under `$HOME`; without a private home they replace the owner's own toolchain and concurrent jobs replace each other's binaries.
- Keep the service `PATH` in `.path` stable. Remove per-shell directories, such as `fnm_multishells`, which disappear with their shell.

Then install and start the service with the runner's `svc.sh`. Restart it after changing `.env` or `.path`.

## Keep parallel jobs isolated

Give every run its own external resources, such as a per-run database branch named from the run ID, and clean them up; use no fixed ports or other shared mutable state. Concurrency groups per pull request or ref cancel superseded runs without serialising unrelated work.

A cancelled job can leave processes running that hold the runner's locks. Pass the cancellation to every process each step started, and have each job end only the leftovers of an earlier job on its own runner, never another runner's, an agent's or the owner's processes.

When agents and CI share the machine, each heavy build or test caps its parallelism so that together they fit the machine. Never remove another run's lock or lease, or stop its server.

## Cap each runner's caches

A persistent runner keeps what its jobs leave: checkouts and build output under `_work`, toolchains and package caches under its private `HOME`, and the setup actions' tool cache. Give each of those caches a cap by size or age, and enforce it while the runner is idle, for example from the runner's job-completed hook (`ACTIONS_RUNNER_HOOK_JOB_COMPLETED` in its `.env`). Trimming a cache only slows the next job that needs it. Keep a cache meant to outlive its job under the runner's private `HOME`, outside the checkout, which checkout cleans.

## Change the pool

GitHub cannot rename a runner. To rename or retire one, wait until it is idle, then stop and uninstall its service and remove its registration with a removal token; register it again under the new name if needed. Verify that every runner is `online` with the expected labels, and that parallel jobs succeed using their private toolchains. To stop execution, disable Actions or stop the runners' services; never route jobs back to hosted runners silently.
