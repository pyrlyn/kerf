---
title: Review notes (Dec 27)
tags:
  - kerf
  - research
---

# Review notes (Dec 27)

Scope: `main` at `fd47c72`. Read closely: [[kerf-core]] (buffer, undo, queue, event loop, file reading, Workspace Trust), [[kerf-binaries]] (spec checks, lockfile, ketch driving, resolve), the [[kerf-ffi]] pointer and buffer helpers, the queue use in [[kerf-remote]], and the Slint 1.19.1 update. Other crates were skimmed. No bug with a wrong result today was confirmed.

## 1. `QueueFull` does not hand the rejected item back, as its docs promise

[crates/kerf-core/src/queue.rs](../../crates/kerf-core/src/queue.rs) lines 5-6 and 14-15 say that nothing is dropped silently and that the caller keeps a rejected item to retry after a drain. `try_push` takes the item by value and answers the unit struct `QueueFull`, so a rejected item is dropped and cannot be retried. The only callers today avoid the loss ([[kerf-remote]] checks `is_full` before pushing; `EventLoop::try_send` / `try_emit` pass the same error on), so nothing is lost yet, but the first producer that follows the documented contract will lose events.

Suggestion: make the error carry the item (`QueueFull<T>(pub T)` with `into_inner`), as `std::sync::mpsc::TrySendError::Full` does, and update `EventLoop` and the tests; or correct the docs to say the item is dropped.

## 2. The vendored Slint bindings now have no upstream

`fd47c72` vendored `pyrlyn/slint-bindings` (archived) under `vendor/slint-bindings` with the Slint pins moved to 1.19.1 and the IME code merged into `ime.rs`. Every later Slint update (Renovate bumps `slint` and `slint-build` only) now needs a hand edit of the vendored manifests, and the 1,800 lines there have no tests in this repository. Suggestion: record the update procedure in [[kerf-slint]] or [[Build]], add the vendored crate to the CI test run, and decide whether the bindings should live in Kerf as a normal crate instead of `vendor/`.
