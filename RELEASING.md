# Releasing

Review the `Unreleased` entries in the [lcov-util changelog](CHANGELOG.md)
and the [lcov changelog](lcov/CHANGELOG.md). With `cargo-release` installed
and crates.io publishing access, start from a clean, up-to-date `master`.

Preview a patch release of both crates:

```sh
cargo release patch --workspace
```

If the preview looks right, run:

```sh
cargo release patch --workspace --execute
```

`cargo release` updates the changelogs, runs the release tests, publishes to
crates.io, and pushes the release commit and tags to `origin`. The tags are
`lcov-v<VERSION>` for `lcov` and `v<VERSION>` for `lcov-util`.

To release a single crate, use `-p lcov` or `-p lcov-util` in place of
`--workspace` in both commands.
