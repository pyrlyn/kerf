---
title: Build and test Kerf
aliases:
  - Build
tags:
  - kerf
  - guide
---

# Build and test Kerf

## Toolchain

The toolchain is pinned in [mise.toml](../mise.toml). Run `mise trust` once in a fresh checkout,
then `mise install`.

| Tool | Version | Source of the pin |
| --- | --- | --- |
| mise | at least 2026.11.14 | `min_version` in `mise.toml` |
| Rust (with `rustfmt`, `clippy`) | 1.100.1 | `mise.toml` |
| Minimum supported Rust | 1.99, edition 2024 | `[workspace.package]` in [Cargo.toml](../Cargo.toml) |
| ketch | 0.0.4 | `mise.toml`; the [[kerf-binaries]] tests run the real binary |
| mold | 3.0.0, Linux only | `mise.toml` |
| cargo-sweep | 0.8.0 | `mise.toml` |
| Swift tools | 6.2, macOS 14 or later | [macos/Package.swift](../macos/Package.swift) |

[toolchain.md](../toolchain.md) lists every program and external crate with the reason it is
there, and the system packages the Linux builds need: fontconfig headers for [[kerf-slint]], GTK 4
headers and Xvfb for [[kerf-gtk]].

### Linkers

- **Linux:** when mise has installed mold, `mise.toml` sets the target `RUSTFLAGS` variables to
  link with `clang` and mold; without mold the default linker stays.
- **Windows (MSVC):** `rust-lld`, set in [.cargo/config.toml](../.cargo/config.toml).
- **macOS:** Apple's linker.
- **Cranelift** is opt-in for dev builds on a nightly toolchain through
  [.cargo/cranelift.toml](../.cargo/cranelift.toml); the file's header gives the command and says
  not to use it for `cargo test` or for release builds.

## Build and test the Rust workspace

From [README.md](../README.md):

```bash
mise install
cargo test --locked --all-targets
cargo build --locked -p kerf-ffi
```

The task cards in [plan/](../plan/README.md) verify Rust changes with:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Things the tests need:

- [[kerf-binaries]] tests run `ketch` from `mise.toml`; `KERF_KETCH` points them at another
  build. They use a local stand-in for the GitHub API and do not touch the network.
- The [[kerf-gtk]] host test needs a display (Xvfb works). Without one it skips, unless
  `KERF_REQUIRE_DISPLAY` is set. On other systems than Linux the test is empty.
- [[kerf-ffi]] has a test that regenerates `include/kerf.h` with cbindgen and fails when the
  committed header is stale. [[kerf-core]], [[kerf-workspace]] and [[kerf-plugin-lock]] have the
  same kind of test for their committed JSON Schemas.
- `cargo test -p kerf-plugin --features interpreter` runs the plugin tests on wasmtime's Pulley
  interpreter (the command is in [plan/T15/task.md](../plan/T15/task.md)).

## Build and test the macOS host

After `kerf-ffi` is built (the Swift package links `target/debug/libkerf_ffi.a`):

```bash
cd macos
swift build --arch arm64
swift test --arch arm64
```

CI also lints the Swift sources:

```bash
xcrun swift-format lint --strict -r Sources Tests Package.swift
```

## Housekeeping tasks

| Command | What it does |
| --- | --- |
| `mise run sweep` | Removes cargo build artifacts unused for one day (`ptools sweep --days 1`). |
| `mise run sweep-dry` | Shows what `sweep` would remove and deletes nothing. |

## CI

[.github/workflows/ci.yml](../.github/workflows/ci.yml) runs on pushes to `main`, on pull
requests against `main` and on manual dispatch. At this commit it has one job, `macos-host`, on
the `xcode-27` runner:

1. install Rust through mise;
2. `cargo build --locked -p kerf-ffi`;
3. `xcrun swift-format lint --strict -r Sources Tests Package.swift`;
4. `swift build --arch arm64`;
5. `swift test --arch arm64`.

The job is skipped for draft pull requests and when the repository variable `MACOS_CI_DISABLED`
is `true`; the test step is skipped when `SKIP_CI_TESTS` is `true`.

> [!warning]
> The workflow does not run `cargo fmt`, `cargo clippy` or `cargo test` at this commit. Its
> header comment still describes a shared Rust workflow with Linux, macOS and Windows targets,
> but no job calls it. Run the Rust checks locally.

Dependency updates come from Renovate ([renovate.json](../renovate.json)).
