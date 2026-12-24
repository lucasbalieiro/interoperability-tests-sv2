# Interoperability Tests Release Process

## Changelog

The changelog is a list of notable changes for each version of the Interoperability Tests. It keeps track of the project's progress and communicates changes to users and the community.

The changelog is automatically generated on each release page, with extra context added as needed, such as:
- General release information.
- Breaking changes.
- Notable changes.
- Dependency updates from `sv2-apps`.

## Release Process

Releases are coordinated with [`sv2-apps`](https://github.com/stratum-mining/sv2-apps). During the test period this project pins `integration_tests_sv2` and `stratum-apps` to an `sv2-apps` release candidate (`vA.B.C-rc.N`, published as a GitHub pre-release; see the [`sv2-apps` release process](https://github.com/stratum-mining/sv2-apps/blob/main/RELEASE.md)). Once `sv2-apps` publishes its final release, the dependencies are updated to the versions published to crates.io.

A release is prepared on a release branch, tested for 7 days, and then published as a GitHub release. Maintainers push the pin and version commits directly to the release branch; other changes go through a PR against it.

### Starting a Release

1. **Prepare `main`:** Before creating the release branch, merge a regular PR on `main` that updates the `sv2-apps` dependencies and code to what the candidate is built on and makes the workspace pass tests. Leave the `branch = "main"` sources in `./Cargo.toml` unchanged, but update `Cargo.lock`: pin the `sv2-apps` packages to the commit the candidate is branched from, and the `stratum` packages to the commit `sv2-apps` locks at that commit. Since the manifest tracks a branch, do this with `cargo update -p <package> --precise <commit>` for each repository (for example `integration_tests_sv2` for `sv2-apps` and `stratum-core` for `stratum`) and check that every package from that repository moved to that commit. The pin commit on the release branch must only change where the dependencies come from.
2. **Create Release Branch:** Create a branch named `release/vX.Y.Z` from that commit of `main`, and set `version` in `./Cargo.toml` to `X.Y.Z` if it does not already match.
3. **Pin `sv2-apps`:** In `./Cargo.toml`, replace `branch = "main"` with `tag = "vA.B.C-rc.N", version = "<version>"` in the `integration_tests_sv2` and `stratum-apps` dependencies, where `vA.B.C-rc.N` is the `sv2-apps` candidate being tested and `<version>` is the version each crate has at that tag (for example `0.8.0` for `integration_tests_sv2` and `0.10.0` for `stratum-apps` at `v0.10.0-rc.1`). Run `cargo update --workspace` to bring `Cargo.lock` in line. The lockfile diff must only touch `source` lines: the `stratum` packages switch from `?branch=main` to the `stratum` candidate tag `sv2-apps` pins while keeping their locked commit, and the `sv2-apps` packages switch to the candidate tag commit. No package versions or checksums change.
4. **Run Tests:** Execute `cargo test --all-targets`, `cargo clippy --all-targets -- -D warnings` and `cargo +nightly fmt --all -- --check` to ensure the workspace passes tests, linting, and formatting.
5. **Push the Release Branch:** CI runs on pushes to `release/v*`.

### Test Period

The test period lasts 7 days, counted from the creation of the release branch.

- The SRI team and community members run the release branch against the endpoints under test. The nightly workflow can be run on the release branch manually via `workflow_dispatch`.
- When `sv2-apps` publishes a new candidate, repeat step 3 with its tag; the 7 days restart from that update.
- A problem is reported as an issue that names the release branch it was found on.
- Maintainers decide whether a reported problem blocks the release. A regression from the previous release blocks it; everything else moves to the next milestone.
- A blocking fix is merged on `main` first, then backported in a PR against `release/vX.Y.Z` and adapted where needed. Maintainers decide whether the fix extends the test period.
- The period ends after 7 days without an open blocking problem.

### Publishing the Release

Once the test period ends with no blocking issues and `sv2-apps` has published the final release:

1. **Update Dependencies:** In `./Cargo.toml`, remove the `git` and `tag` keys from the `integration_tests_sv2` and `stratum-apps` dependencies, leaving the versions published to crates.io by `sv2-apps`. Run `cargo update --workspace` to bring `Cargo.lock` in line.
2. **Push the Release Branch:** CI has to pass on this commit.
3. **Create GitHub Release:** Once CI passes, create the `vX.Y.Z` tag on the release branch and publish a GitHub release with the changelog and release notes.
