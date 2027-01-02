---
title: Remaining work
tags:
  - kerf
  - reference
---

# Remaining work

As of 2026-12-31. Kerf is in development and has no release. 41 of the 53 cards in
[plan/](../plan/README.md) are done: the core, the plugin host, the screen models in Rust, the C ABI
and a macOS editor surface (see [[Overview]]). The models are not connected to screens yet, so there
is no usable app. This note groups the 12 open cards and the work around them. The cards stay the
record of detail.

## P1: a usable macOS app and a checked core

- [ ] **Run the Rust checks in CI.** The shared Rust workflow is gone, so `cargo fmt`, `clippy` and
  `test` do not run, and the Linux host is never built. Done when all three run on pull requests and
  `kerf-gtk` builds on Linux. Source: [ci.cue](../ci/cue/ci.cue), [[Build]].
- [ ] **Build the first macOS screens.** Window shell, welcome and Workspace Trust, navigator and
  Open Quickly, diagnostics and completion, plugins and permissions, terminal, source control. Each
  follows its Figma frame and uses the existing Rust model through [[kerf-ffi]]. Done when a folder
  can be opened, trusted, edited and committed in the app. Source: [T19.2](../plan/T19.2/task.md),
  [T19.3](../plan/T19.3/task.md), [T19.4](../plan/T19.4/task.md), [T19.5](../plan/T19.5/task.md),
  [T19.6](../plan/T19.6/task.md), [T19.7](../plan/T19.7/task.md), [T19.8](../plan/T19.8/task.md).

## P2: planned scope

- [ ] **Decide between AppKit and Kotlin Multiplatform for the UI.** [T19](../plan/T19/task.md)
  builds the screens in AppKit, while [roadmap.md](../roadmap.md) plans a light theme that waits for
  a move to Kotlin Multiplatform. Done when one direction is recorded, before most screens are
  built.
- [ ] **Build the screens that need new models.** Debugger over the Debug Adapter Protocol, remote
  host, editor settings. Done when the three cards are closed. Source:
  [T19.9](../plan/T19.9/task.md), [T19.10](../plan/T19.10/task.md),
  [T19.11](../plan/T19.11/task.md), [[architecture|Architecture]] sections 2.2 and 5.
- [ ] **Return a rejected item from the bounded queue.** The documentation of `QueueFull` promises
  it, `try_push` drops the item. Done when the error carries the item and a test covers it. Source:
  [[2026-12-27-review-notes|Review notes]] section 1.
- [ ] **Move the pinned dependencies to maintained commits.** Finish [T15](../plan/T15/task.md) by
  pinning `wasm-plugin-host` to a merged commit, and point `cox-plugin-api` away from the archived
  repository. Done when no pin refers to a pull request commit or an archived repository. Source:
  [Cargo.toml](../Cargo.toml).
- [ ] **Windows host.** WinUI 3 over the C ABI, approved for later. Done when it has a card and
  shows the editor surface. Source: [roadmap.md](../roadmap.md).

## P3: upkeep

- [ ] **Look after the vendored Slint bindings.** They have no upstream and no tests here. Done when
  the update steps are written down and CI covers them. Source:
  [[2026-12-27-review-notes|Review notes]] section 2, [[kerf-slint]].
- [ ] **Refresh the notes.** [[Build]] describes an older CI, and [[Overview]] and [[kerf-slint]]
  still call the Slint bindings a Git dependency. Done when they match the code.

## In progress

- [#104](https://github.com/pyrlyn/kerf/pull/104) is a backup of a SonarCloud workflow; it needs a
  decision to finish or close it.
- Pending dependency updates are listed in [#103](https://github.com/pyrlyn/kerf/issues/103).
