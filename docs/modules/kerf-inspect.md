---
title: kerf-inspect
tags:
  - kerf
  - module
---

# kerf-inspect

Inspections with quick fixes ([crates/kerf-inspect](../../crates/kerf-inspect)): a plugin export
reads one file and its slice of the core's index and returns diagnostics, each with optional
fixes made of edits.

## Entry points

- [src/contract.rs](../../crates/kerf-inspect/src/contract.rs): the versioned JSON the export
  takes and returns. The export is named `kerf_inspect`; the input (`InspectIn`) carries the ABI
  major as `api = 1`, the file path and text and the file's symbols; the output (`InspectOut`) is
  a list of `Diagnostic`s with a `Severity`, a byte `Span`, a message and `Fix`es. Offsets are
  UTF-8 byte offsets into the text sent. No type denies unknown fields, so an optional field can
  be added without raising `api` ([[architecture#7. Interface versioning]]).
- `run` in [src/runner.rs](../../crates/kerf-inspect/src/runner.rs): builds the input from a
  `kerf_core::TextBuffer` and a `kerf_semantic::Semantic`, calls an `Inspection`, and checks the
  reply. A bad reply is refused whole.
- `Report::apply_fix`: applies one fix as one undoable buffer edit, and refuses a buffer that
  changed under the fix since the run.
- `Inspection`: the trait for the plugin call (JSON bytes in, bytes out). The plugin host is
  behind it, so this crate needs no WASM.

## Caps

| Cap | Value |
| --- | --- |
| Reply size | 1 MiB |
| Diagnostics per reply | 1,000 |
| Fixes per diagnostic | 8 |
| Edits per fix | 1,000 |
| Inserted text per fix | 256 KiB |
| Code, message, title | 64 bytes, 1,024 bytes, 256 bytes |

## Depends on and used by

Depends on [[kerf-core]] and [[kerf-semantic]]. No other crate depends on it yet; [[kerf-plugin]]
does not implement `Inspection` at this commit.
