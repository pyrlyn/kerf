---
title: kerf-gtk
tags:
  - kerf
  - module
---

# kerf-gtk

Kerf's Linux host ([crates/kerf-gtk](../../crates/kerf-gtk)): a GTK 4 window, through the gtk4-rs
bindings, that talks to the core only through the C functions of [[kerf-ffi]]. Kerf's Slint
component draws the editor on the CPU; GTK owns the window, the input, the input method and the
caret. The look is GNOME Text Editor's. The research behind it is in
[[research#Linux host (T17)]].

The crate builds its GTK parts only on Linux. On other targets only the `look` module builds, so
its rules are tested everywhere, and the binary prints a message and fails.

## Entry points

| Item | File | What it is |
| --- | --- | --- |
| `kerf-gtk [FILE…]` | [src/main.rs](../../crates/kerf-gtk/src/main.rs) | The app binary. |
| `app::run` | [src/app.rs](../../crates/kerf-gtk/src/app.rs) | A `GtkApplication` (`io.github.pyrlyn.Kerf`): one window per file, a header bar with an Open button and a main menu, GNOME's shortcuts. |
| `Editor` | [src/editor.rs](../../crates/kerf-gtk/src/editor.rs) | A safe wrapper over the `kerf_editor_*` calls. |
| `EditorView` | [src/view.rs](../../crates/kerf-gtk/src/view.rs) | A `GtkWidget` that shows Kerf's frame as a texture, takes keys and input-method text and draws GTK's caret over the frame. |
| `look` | [src/look.rs](../../crates/kerf-gtk/src/look.rs) | Adwaita light and dark colours, line height, and GTK's caret width and blink rules as plain values. |
| `gnome` | [src/gnome.rs](../../crates/kerf-gtk/src/gnome.rs) | GNOME's monospace font from the desktop settings and the theme's text colour, turned into a `KerfTheme`. |

Shortcuts are listed in [[Usage#The Linux app]].

## Build and test

GTK 4 headers are required (`libgtk-4-dev`; the `v4_14` feature matches GTK 4.14). The host test
[tests/host.rs](../../crates/kerf-gtk/tests/host.rs) runs through a real GTK display: it opens a
file into a window, types through the input method and keys, selects, undoes, redoes and reads
the frame and the caret back. Without a display it skips, unless `KERF_REQUIRE_DISPLAY` is set.
See [[Build]].

## Depends on

[[kerf-ffi]] and `gtk4`, both on Linux only.
