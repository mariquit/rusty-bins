# dura

`dura` reports mounted filesystem space and ranks files and folders under a path. This release targets Linux. It reads `/proc/self/mountinfo` and uses filesystem statistics directly.

## Build and install

To install a GitHub Release binary, follow the [installer instructions](../README.md#install). To build and install from source, run from the public repository root with Rust and Cargo installed:

```sh
cargo build --release --locked --manifest-path dura/Cargo.toml
./install.sh dura --local
dura --help
```

The last command assumes `$HOME/.local/bin` is on `PATH`. The binary can also be copied to another compatible Linux machine with the same CPU architecture and a compatible system runtime. Python, uv, and Cargo are not needed to run the binary.

## Examples

```sh
dura ~/Downloads
dura --top 5 --ext .
dura --json --tmpfs .
```

Folder rows show the scan root and its immediate subfolders, ranked by allocated space excluding nested directories. The total includes the full tree. File and extension sizes are apparent byte counts. `tmpfs` mounts are hidden unless `--tmpfs` is specified. JSON reports sizes as integer byte counts. Paths with invalid UTF-8 are displayed and serialized with replacement characters; they are still scanned using their original filesystem names.
