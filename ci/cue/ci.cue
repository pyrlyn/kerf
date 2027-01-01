package ci

import (
	"github.com/pyrlyn/ci/pipeline"
	shared "github.com/pyrlyn/ci/steps"
)

// The Rust workspace on Linux, the GTK host in crates/kerf-gtk included, and the macOS host in
// macos/. When the repository variable MACOS_CI_DISABLED is set, the macOS job is skipped.
// docs/Build.md describes the jobs: keep the commands there and here the same.
//
// Order: the generated workflows, swift-format, cargo fmt and clippy on Linux, then the Rust tests
// on Linux, then macOS. A failed job stops the later stages.
// A pull request starts CI once, when it is opened or marked ready for review; drafts and later
// pushes start nothing. Comment `/ci` or `run ci` on the pull request to run it for the last commit
// (ci-command.yml). GitHub does not count such a run on the pull request, so `manual-result` copies
// its result to the commit.
workflows: ci: {
	name: "ci"
	on: {
		push: branches: ["main"]
		pull_request: {
			branches: ["main"]
			types:    pipeline.#PullRequestTypes
		}
		workflow_dispatch: null
	}

	// A pull request and the manual runs on its branch share a group, so a new run replaces the old one.
	concurrency: pipeline.#Concurrency & {#push: "ref", "cancel-in-progress": "${{ github.event_name != 'push' }}"}
	permissions: contents: "read"
	env: CARGO_TERM_COLOR: "always"
	jobs: {
		workflows: pipeline.#Generated
		// swift-format needs no Apple SDK. The image has Swift 6.4, like Xcode 27.
		"swift-format": {
			if:                pipeline.#NotDraft
			"runs-on":         "ubuntu-latest"
			container:         "swift:6.4.4-noble"
			"timeout-minutes": 15
			defaults: run: "working-directory": "macos"
			steps: [{
				uses: shared.#Actions.checkout.ref
				with: "persist-credentials": false
			}, {
				name: "Format"
				run:  "swift format lint --strict -r Sources Tests Package.swift"
			}]
		}
		// The feature `interpreter` of kerf-plugin turns on no code in Kerf itself, so clippy has no pass for it.
		"rust-lint": {
			if:                pipeline.#NotDraft
			"runs-on":         "ubuntu-latest"
			"timeout-minutes": 45
			steps: [
				shared.#Checkout & {with: "persist-credentials": false},
				_headers,
				_mise & {with: install_args: "rust"},
				_rustCache,
				{name: "Format", run: "cargo fmt --check"},
				{name: "Clippy", run: "cargo clippy --locked --all-targets -- -D warnings"},
			]
		}
		"rust-test": {
			needs:             ["workflows", "swift-format", "rust-lint"]
			"runs-on":         "ubuntu-latest"
			"timeout-minutes": 60
			// Full debug information makes a target folder of about 20 GB, too much for a hosted runner.
			env: CARGO_PROFILE_DEV_DEBUG: "line-tables-only"
			steps: [
				shared.#Checkout & {with: "persist-credentials": false},
				_headers,
				// The tests of kerf-binaries run the real ketch.
				_mise & {with: install_args: "rust github:pyrlyn/ketch"},
				_rustCache,
				{name: "Build the GTK host", run: "cargo build --locked -p kerf-gtk"},
				{
					name: "tests skipped (SKIP_CI_TESTS)"
					if:   "vars.SKIP_CI_TESTS == 'true' || env.SKIP_CI_TESTS == 'true'"
					run:  #"echo "::notice title=SKIP_CI_TESTS::tests skipped by SKIP_CI_TESTS""#
				},
				{
					// Without KERF_REQUIRE_DISPLAY the host test of kerf-gtk skips itself when it finds no display.
					name: "Test"
					if:   _tests
					env: KERF_REQUIRE_DISPLAY: "1"
					run: "xvfb-run -a cargo test --locked --all-targets"
				},
				{
					// The plugin tests on wasmtime's interpreter, which iOS and Android need (plan/T15/task.md).
					name: "Test the plugin interpreter"
					if:   _tests
					run:  "cargo test --locked -p kerf-plugin --features interpreter"
				},
			]
		}
		"macos-host": {
			needs: ["workflows", "swift-format", "rust-test"]
			if:    "vars.MACOS_CI_DISABLED != 'true'"
			// Fork pull requests keep the hosted label: a self-hosted runner would run their code.
			"runs-on":         "xcode-27"
			"timeout-minutes": 60
			defaults: run: "working-directory": "macos"
			steps: [{
				uses: shared.#Actions.checkout.ref
			}, {
				uses: shared.#Actions.mise.ref
				with: {
					version:      "2026.12.15"
					install_args: "rust"
				}
			}, {
				name: "Build the C ABI library"
				run:  "cargo build --locked -p kerf-ffi"
			}, {
				name: "Build"
				run:  "swift build --arch arm64"
			}, {
				name: "tests skipped (SKIP_CI_TESTS)"
				if:   "vars.SKIP_CI_TESTS == 'true' || env.SKIP_CI_TESTS == 'true'"
				run:  #"echo "::notice title=SKIP_CI_TESTS::tests skipped by SKIP_CI_TESTS""#
			}, {
				if:   "vars.SKIP_CI_TESTS != 'true' && env.SKIP_CI_TESTS != 'true'"
				name: "Test"
				run:  "swift test --arch arm64"
			}]
		}
		"manual-result": pipeline.#ManualResult & {needs: ["workflows", "swift-format", "rust-lint", "rust-test", "macos-host"]}
	}
}

_tests: "vars.SKIP_CI_TESTS != 'true' && env.SKIP_CI_TESTS != 'true'"

// The packages that toolchain.md lists for the Linux builds: fontconfig for kerf-slint, GTK 4 and a
// virtual display for kerf-gtk.
_headers: {
	name: "Install the Linux packages"
	run:  "sudo apt-get update -q && sudo apt-get install -y -q --no-install-recommends libfontconfig1-dev libgtk-4-dev xvfb"
}

// min_version of mise.toml, newer than the default of the pinned pyrlyn/ci revision.
_mise: shared.#MiseInstall & {with: version: "2026.12.15"}

_rustCache: {uses: shared.#Actions.rustCache.ref, with: "save-if": "${{ github.ref == 'refs/heads/main' }}"}
