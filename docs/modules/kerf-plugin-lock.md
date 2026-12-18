---
title: kerf-plugin-lock
tags:
  - kerf
  - module
---

# kerf-plugin-lock

The plugin lockfile ([crates/kerf-plugin-lock](../../crates/kerf-plugin-lock)): a committed
record of which plugin ids, versions and package digests a workspace runs. The file is named
`kerf-plugins.lock`.

```toml
format = 1

[plugins.rust-tools]
version = "0.3.1"
digest = "<64 lowercase hex characters>"
```

The digest is cox's package digest as is: SHA-256 hex over the package tree, the one
`wasm-plugin-host` computes. This crate stores and compares it and never defines a second one.

## Entry points

`Lockfile` in [src/lib.rs](../../crates/kerf-plugin-lock/src/lib.rs):

- `read(path)` and `write(path)`: this crate is the one place that reads and writes the file.
  Reads are capped at 1 MiB because the file is repository input; writes are atomic.
- `pin`, `unpin`, `get`, `iter`: edit and read entries.
- `verify(id, version, digest)`: the check before a package loads. A mismatch and a missing entry
  are typed `VerifyError`s, kept apart from the errors of a broken file.

Unknown fields are refused, a digest must be 64 lowercase hex characters, and a `format` other
than 1 fails to parse.

## Schema

[docs/schema/kerf-plugins.lock.schema.json](../schema/kerf-plugins.lock.schema.json) is generated
from these types; a test fails when the committed file is stale.

## Depends on and used by

No workspace dependency. Used by [[kerf-plugin-manager]].
