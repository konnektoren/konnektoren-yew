# Releasing

Tools: `cargo-release` and `git-cliff`.
Install them with `cargo install cargo-release git-cliff --locked`.

Commit your changes, then run:

```sh
just release          # patch bump
just release minor
just release major
just release 0.9.0    # explicit semantic version
```

`cargo-release` updates the shared version in `Cargo.toml`, runs git-cliff to
generate `CHANGELOG.md`, commits both files and creates a local `v<VERSION>` tag.
Publishing and pushing are disabled in `release.toml`.

`just changelog` regenerates the full changelog without bumping or tagging.
