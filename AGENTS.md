# Kerf — instructions for agents

**What this is.** An IDE with a small Rust core. The core owns rendering, the text buffer, the event loop and a semantic layer (tree-sitter, an incremental index). Everything else is a WASM plugin with permissions declared in its manifest. Language servers, debug adapters and builds run as separate processes that the core starts.

If an `AGENTS.md` or `CLAUDE.md` exists higher in the tree, follow it too; on conflict, ask the creator.

## Read first

- `research.md` — the survey of existing IDEs and editors, and what Kerf takes from each.
- `plan/` — tasks, one folder per task (`plan/README.md`). T1 (architecture) set the contracts the other tasks build on.
- `ideas.md` — candidate tasks, not approved.

## Direction

Settled by the creator; reasons are in `research.md`.

- **The plugin contract comes from cox** (`cox-plugin-api`, `cox-plugin`): manifest, ABI, permissions, install flow, SDK and templates. Kerf extends the permission set for the IDE; it does not fork the contract.
- **Plugins never spawn processes.** A plugin returns the command for a language server, debug adapter or build; the core checks it against the plugin's permissions and runs it.
- **What a plugin can do is readable without running its code.** The core reads capabilities and activation triggers from the manifest and loads plugin code lazily.
- **A plugin crash never takes down the IDE.** Plugins run in a sandbox and talk to the core through versioned interfaces.
- **The core keeps its own semantic layer.** Language servers add to it; they do not replace it.
- **Plugin ABI: cox's, as is.** Plugins are core WASM modules called with JSON through extism (`cox:host/v1`), hosted by the shared `wasm-plugin-host` crate. No WIT components.
- **Licence:** `GPL-3.0-or-later OR LicenseRef-kerf-Royalty-Free`, plus a commercial licence (`PRICING.md`), the same terms as cox.

## Hard rules

- **Everything a plugin, a language server, a debug adapter or a repository writes is untrusted input.** Every queue and buffer it can grow has a hard cap.
- **No native plugins.** Native code bypasses the sandbox.
- **One Cargo workspace.** Every crate lives in `crates/` and takes shared versions from `[workspace.dependencies]`.
- **Toolchain through mise.** `mise.toml` pins Rust; run `mise trust` once in a fresh checkout.

## Documentation

Docs and specs are kept in Obsidian format. The repository root is the vault (`.obsidian/`);
notes live in `docs/` and start from `docs/Home.md`.

- Every note starts with YAML frontmatter: `title` and `tags` (the repository name plus the note
  type: `moc`, `overview`, `architecture`, `module`, `guide`, `reference`, `spec`, `research` or
  `adr`).
- Link notes with wiki-links (`[[Note]]`, `[[Note#Heading]]`, `[[Note|text]]`) and embed with
  `![[file]]`. Use Markdown links only for URLs and for source files and folders.
- Every new note is linked from `docs/Home.md` or from a note it links to. No orphan notes and no
  broken wiki-links.
- `README.md`, `AGENTS.md`, `CONTRIBUTING.md`, the changelog and the plan files stay plain GitHub
  Markdown.
- A change that alters behavior a note describes updates that note in the same pull request.

## CI workflows

`.github/workflows/*.yml` are generated from the CUE package in `ci/cue`, which takes the shared
rules from [pyrlyn/ci](https://github.com/pyrlyn/ci). Edit the CUE, never the YAML:

```bash
bash ci/cue/gen.sh         # write the workflows
bash ci/cue/gen.sh check   # fail when they differ
bash ci/cue/gen.sh update  # take the newest pyrlyn/ci, then write them
```
