---
title: kerf-binaries
tags:
  - kerf
  - module
---

# kerf-binaries

Language-server and debug-adapter binaries ([crates/kerf-binaries](../../crates/kerf-binaries)),
pinned to a release asset and its SHA-256 and installed from GitHub releases through ketch.

Kerf drives the `ketch` command line instead of linking ketch as a library. The crate
documentation gives the reasons: the library is unpublished, would pull SQLite, an async GitHub
client and signature stacks into the IDE, and is GPL-only, which would remove Kerf's royalty-free
licence option.

## Entry points

- `BinarySpec`, `Pin` in [src/spec.rs](../../crates/kerf-binaries/src/spec.rs): what a pinned
  binary is. A spec arrives from a plugin manifest, so `validate` checks every field before it
  reaches a file name, a lockfile or a command line.
- `Installer` in [src/lib.rs](../../crates/kerf-binaries/src/lib.rs):
  - `new(program, root)`: the `ketch` program and a ketch root that belongs to Kerf alone.
  - `install(&spec)`: writes a one-entry `ketch.lock` for the host target and runs `ketch sync` on
    it. ketch refuses an asset whose digest differs before unpacking it, and refuses a download
    over the size cap.
  - `resolve(&spec)`: returns the installed path the core spawns.
  - `with_limits`, `with_github_api`: change the caps, or point ketch at another API base (the
    tests use a local one).
- [src/lockfile.rs](../../crates/kerf-binaries/src/lockfile.rs): the one place that writes ketch's
  lockfile format.

## Caps

| Cap | Default | Enforced by |
| --- | --- | --- |
| Download size | 256 MiB | ketch |
| Installed tree size | 1 GiB | Kerf: it measures the tree after the install and uninstalls it when it is over |

## Tests

[tests/install.rs](../../crates/kerf-binaries/tests/install.rs) runs the real `ketch` from
`mise.toml` against a loopback stand-in for the GitHub API. Set `KERF_KETCH` to use another build.

## Depends on and used by

No workspace dependency. No other crate depends on it yet.
