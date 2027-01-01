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
`slint-bindings-core` requires) and `slint-bindings-core` (vendored, see below). Used by [[kerf-ffi]]. On
Linux it needs the fontconfig headers ([toolchain.md](../../toolchain.md)).

## The vendored bindings

`slint-bindings-core` and the two crates it needs, `slint-embed` and `slint-dart-interpreter`, are
copied into [vendor/slint-bindings](../../vendor/slint-bindings) from pyrlyn/slint-bindings at
`9c1b353`. That repository is archived, so there is nothing to pull: Kerf maintains the copy.
[ORIGIN](../../vendor/slint-bindings/ORIGIN) says what Kerf changed in it.

Cargo treats path dependencies inside the repository as workspace members. So
`cargo test --all-targets` and `cargo clippy --all-targets` in the root include the three crates
and their tests, and `-p` selects one of them.

### Updating Slint

All Slint crates have to be on the same exact version. Renovate changes only `slint` and
`slint-build` in the root `Cargo.toml`, so its pull request does not resolve until the vendored
manifests follow.

1. List every pin, in the root manifest and the three vendored ones:

   ```bash
   git grep -nE '(slint[a-z-]*) = .*"=[0-9]' -- '*.toml'
   ```

2. Set all of them to the new version. The `i-slint-*` crates are internal to Slint and can change
   in any release, so read the compile errors rather than expect a drop-in update.
3. Build and test. The first command also updates `Cargo.lock`:

   ```bash
   cargo check -p kerf-slint
   cargo test --locked --all-targets -p kerf-slint -p slint-bindings-core -p slint-embed -p slint-dart-interpreter
   ```

4. `gpu.rs` and its test are compiled only on macOS and Windows, with Slint's `unstable-wgpu-*`
   feature. Run the same test command on a Mac. When Slint moves to another wgpu version, the name of
   that feature changes too.
5. Update the version in the comment above `slint-bindings-core` in the root `Cargo.toml`, in
   `ORIGIN` and in [toolchain.md](../../toolchain.md).
