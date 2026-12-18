---
title: kerf-semantic
tags:
  - kerf
  - module
---

# kerf-semantic

Kerf's semantic layer ([crates/kerf-semantic](../../crates/kerf-semantic)): a tree-sitter tree per
open file, re-parsed incrementally from `kerf_core::EditEvent`s, and a symbol index of
definitions and references that re-indexes only the edited file. The core keeps this layer of its
own; language servers add to it and do not replace it ([[architecture#2.1 What the core owns]]).

Languages so far: Rust (`.rs`) and Python (`.py`, `.pyi`), chosen by file extension.

## Entry points

`Semantic` in [src/lib.rs](../../crates/kerf-semantic/src/lib.rs):

| Method | What it does |
| --- | --- |
| `new` | Loads the grammars and compiles their tags queries. |
| `open(path, source)` | Parses and indexes a file, replacing it if it is already open. |
| `edit` | Applies an edit event: incremental re-parse and re-index of that file. |
| `merge_lsp` | Adds a language server's document symbols and reference locations that tree-sitter missed; returns a `MergeReport`. |
| `symbols`, `definitions`, `references` | Read the index. |
| `version`, `close`, `sexp` | A per-file version that is never reused, closing a file, and the tree as an S-expression. |

Every `Symbol` carries its `Role` and its `Source` (`TreeSitter` or `LanguageServer`). Symbols
merged from a language server are dropped when the file is edited
([[architecture#8. Decisions on the open points]], decision 10).

Other files: [src/document.rs](../../crates/kerf-semantic/src/document.rs) (one open file and its
tree), [src/index.rs](../../crates/kerf-semantic/src/index.rs) (the tags queries and the index),
[src/lsp.rs](../../crates/kerf-semantic/src/lsp.rs) (checking server answers).

## Caps

File text and server answers are untrusted.

| Cap | Value |
| --- | --- |
| `MAX_FILE_BYTES` | 8 MiB per file |
| `MAX_FILES` | 50,000 open files |
| `MAX_SYMBOLS_PER_FILE` | 100,000 |

A symbol from a language server is kept only when its range lands, inside the file, on an
identifier with the name it claims.

## Tests

[tests/recall.rs](../../crates/kerf-semantic/tests/recall.rs) measures definition and reference
recall on labelled Rust and Python fixtures, for tree-sitter alone and with a scripted
language-server answer file merged in.

## Depends on and used by

Depends on [[kerf-core]] for the edit-event type, and on `tree-sitter`, `tree-sitter-rust`,
`tree-sitter-python` and `gen-lsp-types`. Used by [[kerf-navigator]], [[kerf-inspect]],
[[kerf-remote]] and [[kerf-ffi]], and by the tests of [[kerf-lsp]].
