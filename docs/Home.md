---
title: Kerf documentation
aliases:
  - Home
tags:
  - kerf
  - moc
---

# Kerf documentation

Kerf is an IDE with a small Rust core and sandboxed WASM plugins. This note is the map of the
vault: every note is linked from here.

## Start here

- [[Overview]]: what Kerf is, what works today and what is planned.
- [[architecture|Architecture]]: the contracts the code builds on: core boundary, plugin
  lifecycle, IDE permissions, process supervision, Workspace Trust, interface versioning.
- [[research|Research]]: how other editors and IDEs are built, and what Kerf takes from each.
- [[remaining-work|Remaining work]]: what is left to do, by priority.

## Code

- [[Modules]]: the crate map with the dependency graph, one note per crate.

Core and semantic layer:

- [[kerf-core]]: text buffer, editor, event loop, Workspace Trust.
- [[kerf-semantic]]: tree-sitter parse and symbol index.
- [[kerf-lsp]]: language-server client.
- [[kerf-dap]]: debugger session model.
- [[kerf-inspect]]: inspections with quick fixes.
- [[kerf-complete]]: local inline completion.

Plugins:

- [[kerf-plugin]]: the WASM plugin host.
- [[kerf-plugin-lock]]: the plugin lockfile.
- [[kerf-plugin-manager]]: the plugins list and the permission prompt.
- [[kerf-binaries]]: language-server and debug-adapter binaries through ketch.

Screen models:

- [[kerf-workspace]]: recent folders, opening a folder, the trust prompt.
- [[kerf-navigator]]: file tree and Open Quickly.
- [[kerf-terminal]]: integrated terminals.
- [[kerf-scm]]: source control.

Hosts and the boundary to them:

- [[kerf-slint]]: the editor surface.
- [[kerf-ffi]]: the C ABI.
- [[macos-host|macOS host]]: the Swift package in `macos/`.
- [[kerf-gtk]]: the Linux host.
- [[kerf-remote]]: the remote protocol and the headless host.

## Working on Kerf

- [[Build]]: toolchain, build, test, lint and CI.
- [[Usage]]: running the hosts, the remote host, library entry points and the files Kerf keeps.
- [[2026-12-27-review-notes|Review notes (Dec 27)]]: findings of the Dec 27 repository review.

## Files outside the vault

These stay plain GitHub Markdown and are linked, not converted:

- [README.md](../README.md): the repository front page.
- [AGENTS.md](../AGENTS.md): direction and hard rules for contributors.
- [plan/](../plan/README.md): tasks, one folder per task.
- [roadmap.md](../roadmap.md): approved later work.
- [ideas.md](../ideas.md): candidate tasks, not approved.
- [toolchain.md](../toolchain.md): every program and crate the repository uses, with the reason.
- [docs/README.md](README.md): the older documentation index.
- [docs/site.md](site.md): copy for the project website.
- [docs/schema/kerf-plugins.lock.schema.json](schema/kerf-plugins.lock.schema.json): JSON Schema
  of the plugin lockfile.
- [brand/README.md](../brand/README.md): the logo and how to use it.
- [PRICING.md](../PRICING.md) and [LICENSE](../LICENSE): licence terms.
