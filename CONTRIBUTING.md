# Contributing to Rusty Bins

Follow the [Code of Conduct](CODE_OF_CONDUCT.md) in project spaces. Report suspected vulnerabilities privately as described in the [Security Policy](SECURITY.md).

## Licensing and sign-off

The software is licensed under the [Apache License, Version 2.0](LICENSE). By submitting a contribution, you agree to license it under the same terms. There is no contributor license agreement. You retain the copyright to your contribution.

Sign off each commit under the [Developer Certificate of Origin 1.1](DCO):

```sh
git commit -s
```

Use your real name and a working email address. Check `git log -1 --format=%B` for the `Signed-off-by:` trailer.

Use appropriate copyright and `SPDX-License-Identifier: Apache-2.0` comments in new Rust source files, tests, and scripts. Preserve existing notices. If you adapt material from another project, identify the source and its license in your pull request, mark modifications where required, and add applicable attribution to [NOTICE](NOTICE).

## Local checks

Each tool is an independent Rust crate. For `dura`, run these checks from the repository root on Linux:

```sh
cargo fmt --manifest-path dura/Cargo.toml --check
cargo clippy --manifest-path dura/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path dura/Cargo.toml --locked
cargo build --manifest-path dura/Cargo.toml --release --locked
bash -n install.sh
git diff --check
```

For installer changes, use `./install.sh dura --local --bin-dir DIR` with a temporary directory in place of `DIR`. If you change downloads or checksum verification, test the affected remote install path as well.

## Issues and pull requests

Check existing issues before opening a report. Include the tool, release tag or commit, OS and architecture, command, expected behavior, and actual output. Remove credentials and private file paths from examples.

Keep pull requests focused. Describe the problem, the change, and the checks you ran. Add regression coverage for behavior changes and update the relevant tool's documentation when its interface changes. Verify that every commit is signed off.
