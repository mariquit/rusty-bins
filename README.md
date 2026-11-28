# Rusty Bins

Native command-line tools. The first tool, [dura](dura/README.md), combines filesystem space and directory usage reports.

## Install

Download the installer and run it:

```sh
curl -fLO https://raw.githubusercontent.com/mariquit/rusty-bins/main/install.sh
bash install.sh dura
```

`install.sh` uses a local Cargo release build if one exists beside the script under `dura/target/release/`. Otherwise it downloads a GitHub Release asset and verifies its SHA-256 checksum before installing it. Use `--local` or `--remote` to choose the source explicitly, `--version v0.1.0` to pin a GitHub release, or `--bin-dir DIR` to change the destination from `~/.local/bin`.

The published `dura` binary is for Linux x86-64 with glibc 2.34 or newer. Remote installs require `curl` and `sha256sum`; automatic version lookup also requires `jq`. On other Linux architectures, build locally with Cargo.

## Publish a release

Tag each tool independently as `<tool>-v<version>`, matching its `Cargo.toml` version. Build from the exact commit you are tagging. From the public repository root, after running the crate's checks and pushing the commit to `main`, publish `dura` with:

```sh
cargo build --release --locked --manifest-path dura/Cargo.toml
assets=$(mktemp -d)
install -m 755 dura/target/release/dura "$assets/dura-linux-x86_64"
(cd "$assets" && sha256sum dura-linux-x86_64 > dura-linux-x86_64.sha256)
git tag dura-v0.1.0
git push origin refs/tags/dura-v0.1.0
gh release create dura-v0.1.0 --verify-tag --title 'dura v0.1.0' \
  "$assets/dura-linux-x86_64" "$assets/dura-linux-x86_64.sha256"
```

Use a Linux x86-64 build environment for this asset. Check the resulting binary's glibc requirement against the documented minimum before publishing.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for checks and commit sign-off, [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) for community standards, and [SECURITY.md](SECURITY.md) for private vulnerability reporting.

## License

Copyright (c) 2026 John Anthony Mariquit <john@mariquit.com>.

The software is licensed under the [Apache License, Version 2.0](LICENSE). See [NOTICE](NOTICE) for attribution.
