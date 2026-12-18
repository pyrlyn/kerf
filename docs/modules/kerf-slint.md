---
title: kerf-slint
tags:
  - kerf
  - module
---

# kerf-slint

Kerf's editor surface as a Slint component ([crates/kerf-slint](../../crates/kerf-slint)). It
draws a `kerf_core::Frame` on the CPU, through `slint-bindings-core`'s `EmbeddedHost`, into an
RGBA buffer the native host owns. It replaced Kerf's earlier GPU renderer; the decision and its
sources are in [[research#7. UI shell (T12)]].

## Entry points

- [ui/editor.slint](../../crates/kerf-slint/ui/editor.slint): the component, compiled to Rust by
  `slint-build` in [build.rs](../../crates/kerf-slint/build.rs).
- `SlintView` in [src/lib.rs](../../crates/kerf-slint/src/lib.rs):
  - `new(width, height, scale, &theme)`, `resize`, `set_theme`;
  - `draw(&mut [u8])` writes the frame, 4 bytes per pixel; `frame_len` is the buffer size needed;
  - `caret()` returns the caret rectangle in logical points, so a host can place its own caret;
  - it implements `kerf_core::Render`.
- `Theme`: the look, supplied by the host: font family and size, line height, background, text,
  selection and caret colours, caret width, and `draw_caret`. Hosts with a system caret leave
  `draw_caret` off. Sizes are logical points. The default is a light theme for hosts with no
  platform theme to read.

Everything here is single-threaded, as Slint is: call it from the thread that created the view.

## Depends on and used by

Depends on [[kerf-core]], `slint` (software renderer only, pinned to the exact version
`slint-bindings-core` requires) and `slint-bindings-core` (a git pin). Used by [[kerf-ffi]]. On
Linux it needs the fontconfig headers ([toolchain.md](../../toolchain.md)).
