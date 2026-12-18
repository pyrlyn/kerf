---
title: macOS host
tags:
  - kerf
  - module
---

# macOS host

The macOS host is a SwiftPM package in [macos/](../../macos)
([Package.swift](../../macos/Package.swift): Swift tools 6.2, macOS 14 or later). It links the
static library of [[kerf-ffi]] from `target/debug/libkerf_ffi.a`, so build that crate first
([[Build#Build and test the macOS host]]).

## Targets

| Target | Kind | What it holds |
| --- | --- | --- |
| `CKerf` | system library | A module map over `crates/kerf-ffi/include/kerf.h`; no copy of the header. |
| `KerfKit` | library | `Editor`, `EditorView` and `XcodeTheme`, over `CKerf`. |
| `KerfUI` | library | The UI Kit as AppKit views. It has no Rust dependency. |
| `Kerf` | executable | The AppKit app. |
| `KerfKitTests`, `KerfUITests` | tests | |

## KerfKit

- `Editor` ([Editor.swift](../../macos/Sources/KerfKit/Editor.swift)): a Swift owner of the
  editor handle that turns a `KerfStatus` into a thrown `KerfError`.
- `EditorView` ([EditorView.swift](../../macos/Sources/KerfKit/EditorView.swift)): an `NSView`
  that adopts `NSTextInputClient`. Kerf's Slint component draws the text on the CPU and the view
  shows the frame as its layer's contents; AppKit supplies the input, the system caret
  (`NSTextInsertionIndicator`) and the theme.
- `XcodeTheme` ([XcodeTheme.swift](../../macos/Sources/KerfKit/XcodeTheme.swift)): reads the
  user's current Xcode editor theme for Light or Dark from Xcode's own files at run time, never
  copying them. Anything missing or malformed falls back to Kerf's own theme.

## KerfUI

Tokens and controls for the IDE screens, built for task T19.1 in
[plan/](../../plan/README.md):

- [Tokens.swift](../../macos/Sources/KerfUI/Tokens.swift): `KerfColor`, `KerfSpace`, `KerfRadius`.
- [Typography.swift](../../macos/Sources/KerfUI/Typography.swift): `KerfTextStyle`.
- [Icons.swift](../../macos/Sources/KerfUI/Icons.swift): `KerfIcon`.
- [Controls/](../../macos/Sources/KerfUI/Controls): `KerfButton`, `KerfIconButton`,
  `KerfTextField`, `KerfSelect`, `KerfChip`, `KerfStatus`, `KerfKey`, `KerfCountBadge`,
  `KerfAvatar`, `KerfSpinner`, `KerfProgressBar`, `KerfSwitch`, `KerfCheckbox`,
  `KerfSegmentedControl`.
- [Gallery.swift](../../macos/Sources/KerfUI/Gallery.swift): `KerfGallery`, every control and
  icon on one dark page.

The tokens are dark only ([roadmap.md](../../roadmap.md)).

## The app

[main.swift](../../macos/Sources/Kerf/main.swift): one window per file around an `EditorView`,
with the App, File and Edit menus. `swift run Kerf <file>` opens a file and
`swift run Kerf --ui-kit` shows the gallery; see [[Usage#The macOS app]].

The app does not use the screen models of [[kerf-ffi]] yet. The IDE screens are task T19, of
which only the UI Kit is done.
