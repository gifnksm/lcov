# Releasing

Review the `Unreleased` entries in the [lcov-util changelog](CHANGELOG.md) and
the [lcov changelog](lcov/CHANGELOG.md). Start from a clean, up-to-date `main`
with the [development tools](CONTRIBUTING.md) installed.

Before cutting a release, configure the GitHub `crates-io` environment to
approve deployments from `v[0-9]*` and `lcov-v[0-9]*` tags. Protect both tag
patterns with a tag ruleset that permits release maintainers to create tags.
Enable immutable releases and register `gifnksm/lcov`, `release.yml`, and
`crates-io` as the Trusted Publisher for each crate. See the
[Rust template setup guide].

## Release a Crate

If both crates need a release, release `lcov` first and wait for the new version
to appear on crates.io before releasing `lcov-util`.

Preview the release from the workspace root. Replace `lcov` with `lcov-util` to
release the CLI crate, and use the appropriate version increment.

```sh
mise exec -- cargo release patch --package lcov
```

Review the planned changes, then run:

```sh
mise exec -- cargo release patch --package lcov --execute
```

`cargo-release` updates the crate version and changelog, runs the pre-release
checks, and pushes the release commit and tag. The tag is `lcov-v<VERSION>` for
the library or `v<VERSION>` for the CLI.

Approve the `crates-io` deployment in GitHub Actions and wait for the Release
workflow to finish. The workflow publishes the crate and then the GitHub
Release. For `lcov-util`, the release also includes attested archives with both
executables, shell completions, man pages, and third-party license notices.

[Rust template setup guide]: https://github.com/gifnksm/rust-template#setup
