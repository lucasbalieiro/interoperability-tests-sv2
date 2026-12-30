# Interoperability Tests Release Process

## Changelog

The changelog is a list of notable changes for each version of the Interoperability Tests. It keeps track of the project's progress and communicates changes to users and the community.

The changelog is automatically generated on each release page, with extra context added as needed, such as:
- General release information.
- Breaking changes.
- Notable changes.
- Dependency updates from `sv2-apps`.

## Release Process

Releases are coordinated with [`sv2-apps`](https://github.com/stratum-mining/sv2-apps). An Interoperability Tests release is cut only after `sv2-apps` publishes a final release (`vA.B.C`); this project then uses the versions of `integration_tests_sv2` and `stratum-apps` published to crates.io. `main` continues to track `sv2-apps` `main`.

A release is prepared on a release branch, validated by a manual run of the suite, and published as a GitHub release. Maintainers push the release commits directly to the release branch; other changes go through a PR against it.

### Preparing a Release

1. **Choose the Release Base:** Once `sv2-apps` publishes its final release, choose the latest commit of `main` whose code and dependencies build and pass tests against the crates published for that release. Commits merged to `main` afterwards that depend on newer `sv2-apps` commits stay on `main` and belong to the next release.
2. **Create Release Branch:** Create a branch named `release/vX.Y.Z` from that commit of `main`, and set `version` in `./Cargo.toml` to `X.Y.Z` if it does not already match.
3. **Use Published Dependencies:** In `./Cargo.toml`, replace the `git` and `branch` keys in the `integration_tests_sv2` and `stratum-apps` dependencies with the versions published to crates.io by `sv2-apps`. Run `cargo update --workspace` to bring `Cargo.lock` in line; no `sv2-apps` or `stratum` git sources should remain. If a change from `main` must ship in this release, bring it in through a PR against the release branch and adapt it to the published dependencies.
4. **Run Tests:** Execute `cargo test --all-targets`, `cargo clippy --all-targets -- -D warnings` and `cargo +nightly fmt --all -- --check` to ensure the workspace passes tests, linting, and formatting.
5. **Push the Release Branch:** CI runs on pushes to `release/v*`.

### Manual Validation

There is no fixed waiting period: before publishing, run the suite manually on the release branch and confirm it passes. Dispatch the nightly workflow on the branch via `workflow_dispatch`, or run `sv2-compliance` against the endpoints under test.

- Report failures as issues that name the release branch. A regression from the previous release blocks publishing; other findings move to the next milestone.
- A blocking fix is merged on `main` first when it applies there, then backported in a PR against `release/vX.Y.Z` and adapted where needed. Rerun the checks and the manual suite after the fix.

### Publishing the Release

Once the checks, CI, and the manual suite run pass:

1. **Create GitHub Release:** Create the `vX.Y.Z` tag on the release branch and publish a GitHub release with the changelog and release notes.
