#!/usr/bin/env bash
# Copyright (c) 2026 John Anthony Mariquit <john@mariquit.com>
# SPDX-License-Identifier: Apache-2.0

set -euo pipefail

usage() {
    cat <<'EOF'
Usage: install.sh [dura] [--local | --remote] [--version VERSION] [--bin-dir DIR]

Install into ~/.local/bin by default. Use a local release build if available;
otherwise download the latest stable GitHub Release for the tool.
  --local            Require a local Cargo release build.
  --remote           Download from GitHub even if a local build exists.
  --version VERSION  Download a specific release, such as v0.1.0.
  --bin-dir DIR      Install to DIR instead of ~/.local/bin.
EOF
}

fail() {
    printf 'install.sh: %s\n' "$*" >&2
    exit 1
}

repo=mariquit/rusty-bins
tool=
mode=auto
version=
bin_dir=
while (($#)); do
    case "$1" in
        -h|--help) usage; exit 0 ;;
        --local|--remote)
            [[ $mode == auto || $mode == "${1#--}" ]] || fail 'Choose either --local or --remote.'
            mode=${1#--}
            ;;
        --version|--bin-dir)
            [[ -n ${2:-} && $2 != --* ]] || fail "$1 requires a value."
            if [[ $1 == --version ]]; then version=$2; else bin_dir=$2; fi
            shift
            ;;
        dura)
            [[ -z $tool ]] || fail 'Specify only one tool.'
            tool=$1
            ;;
        *) fail "Unknown argument: $1. See --help." ;;
    esac
    shift
done
tool=${tool:-dura}
bin_dir=${bin_dir:-${HOME:?Set HOME or pass --bin-dir}/.local/bin}
[[ $(uname -s) == Linux ]] || fail 'dura is available for Linux only.'

if [[ -n $version ]]; then
    [[ $mode != local ]] || fail '--version cannot be combined with --local.'
    version=${version#v}
    [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail 'Use a version such as v0.1.0.'
    mode=remote
fi

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
local_binary=$script_dir/$tool/target/release/$tool
if [[ $mode != remote && -f $local_binary && -x $local_binary ]]; then
    source_binary=$local_binary
    source_label='local build'
else
    [[ $mode != local ]] || fail "No local build at $local_binary. Build it with Cargo first."
    arch=$(uname -m)
    [[ $arch == x86_64 ]] || fail "No published binary for Linux $arch. Build locally and use --local."
    command -v curl >/dev/null || fail 'Remote installation requires curl.'
    command -v sha256sum >/dev/null || fail 'Remote installation requires sha256sum.'

    if [[ -n $version ]]; then
        tag=$tool-v$version
    else
        command -v jq >/dev/null || fail 'Latest-release lookup requires jq. Install jq or pass --version.'
        page=1
        while :; do
            releases=$(curl -q --fail --silent --show-error --location --proto '=https' --proto-redir '=https' \
                "https://api.github.com/repos/$repo/releases?per_page=100&page=$page")
            tag=$(jq -r --arg tool "$tool" '[.[] | select(.draft == false and .prerelease == false)
                | .tag_name | select(test("^" + $tool + "-v[0-9]+\\.[0-9]+\\.[0-9]+$"))][0] // empty' <<< "$releases")
            [[ -z $tag ]] || break
            [[ $(jq length <<< "$releases") == 100 ]] || fail "No stable GitHub release found for $tool."
            ((page += 1))
        done
    fi

    tmp=$(mktemp -d)
    trap 'rm -rf -- "$tmp"' EXIT
    asset=$tool-linux-$arch
    url=https://github.com/$repo/releases/download/$tag/$asset
    for suffix in '' .sha256; do
        curl -q --fail --silent --show-error --location --retry 2 --proto '=https' --proto-redir '=https' \
            --output "$tmp/$asset$suffix" "$url$suffix"
    done
    read -r checksum _ < "$tmp/$asset.sha256"
    [[ $checksum =~ ^[[:xdigit:]]{64}$ ]] || fail "Invalid checksum for $asset."
    (cd -- "$tmp" && printf '%s  %s\n' "$checksum" "$asset" | sha256sum --check --status) || fail "Checksum mismatch for $asset."
    source_binary=$tmp/$asset
    source_label="GitHub release $tag"
fi

install -D -T -m 755 -- "$source_binary" "$bin_dir/$tool"
printf 'Installed %s to %s/%s (%s)\n' "$tool" "$bin_dir" "$tool" "$source_label"
case ":${PATH:-}:" in
    *":$bin_dir:"*) ;;
    *) printf 'Add %s to PATH to run %s by name.\n' "$bin_dir" "$tool" ;;
esac
