package ci

import (
	"github.com/pyrlyn/ci/pipeline"
	shared "github.com/pyrlyn/ci/steps"
)

// The macOS host in macos/: swift-format, then the build and the tests. The Rust jobs came from
// ci-rust.yml of pyrlyn/ci, which is gone, so cargo fmt, clippy and test do not run here. When the
// repository variable MACOS_CI_DISABLED is set, the macOS job is skipped.
//
// Order: swift-format on Linux, then macOS. A failed job stops the rest.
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
		"macos-host": {
			needs: ["workflows", "swift-format"]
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
		"manual-result": pipeline.#ManualResult & {needs: ["workflows", "swift-format", "macos-host"]}
	}
}
