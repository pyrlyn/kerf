# T15. Mobile plugin backend: done

Result: plugins run on wasmtime's Pulley interpreter where a JIT is not possible. `wasm-plugin-host` has the feature `pulley` (pyrlyn/crates#107, `50b7cc4`), and `kerf-plugin` turns it on for iOS and Android and behind its feature `interpreter`. Kerf now pins `wasm-plugin-host` to the merged commit instead of the pull-request commit `8ebbef6`; the crate's folder is the same in both. `crates/kerf-plugin/tests/plugins.rs` passes unchanged with and without the feature on Linux. The Rust jobs, this one included, are missing from CI today and come back with pyrlyn/kerf#123. The choice and its limits are in `research.md` §8.

Commits: pyrlyn/kerf#39 (`2159dd0`).
