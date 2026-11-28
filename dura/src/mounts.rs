// Copyright (c) 2026 John Anthony Mariquit <john@mariquit.com>
// SPDX-License-Identifier: Apache-2.0

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

use rustix::fs::statvfs;
use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct Filesystem {
    pub source: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub size_bytes: u128,
    pub use_percent: u128,
    pub free_bytes: u128,
    pub mountpoints: Vec<String>,
}

fn unescape(mut field: &[u8]) -> OsString {
    let mut decoded = Vec::with_capacity(field.len());
    while let Some((&byte, rest)) = field.split_first() {
        let escaped = match field.get(..4) {
            Some(b"\\040") => Some(b' '),
            Some(b"\\011") => Some(b'\t'),
            Some(b"\\012") => Some(b'\n'),
            Some(b"\\134") => Some(b'\\'),
            _ => None,
        };
        decoded.push(escaped.unwrap_or(byte));
        field = if escaped.is_some() { &field[4..] } else { rest };
    }
    OsString::from_vec(decoded)
}

fn parse_mount(line: &[u8]) -> Option<(PathBuf, OsString, String)> {
    let separator = line.windows(3).position(|chunk| chunk == b" - ")?;
    let target = line[..separator].split(|&byte| byte == b' ').nth(4)?;
    let mut fs = line[separator + 3..].split(|&byte| byte == b' ');
    let kind = String::from_utf8_lossy(fs.next()?).into_owned();
    let source = unescape(fs.next()?);
    Some((unescape(target).into(), source, kind))
}

pub(crate) fn read(include_tmpfs: bool) -> io::Result<(Vec<Filesystem>, usize)> {
    let mountinfo = fs::read("/proc/self/mountinfo")?;
    let mut mounts = Vec::new();
    let mut indices = HashMap::new();
    for (target, source, kind) in mountinfo
        .split(|&byte| byte == b'\n')
        .filter_map(parse_mount)
    {
        let index = *indices.entry(target.clone()).or_insert(mounts.len());
        if index == mounts.len() {
            mounts.push((target, source, kind));
        } else {
            mounts[index] = (target, source, kind);
        }
    }

    let mut groups = BTreeMap::new();
    let mut skipped = 0;
    for (target, source, kind) in mounts {
        let is_tmpfs = kind == "tmpfs";
        if is_tmpfs && !include_tmpfs {
            continue;
        }
        let Ok(usage) = statvfs(&target) else {
            skipped += 1;
            continue;
        };
        if usage.f_blocks == 0 {
            continue;
        }

        let block_size = u128::from(if usage.f_frsize == 0 {
            usage.f_bsize
        } else {
            usage.f_frsize
        });
        let size_bytes = u128::from(usage.f_blocks) * block_size;
        let free_bytes = u128::from(usage.f_bavail) * block_size;
        let used = u128::from(usage.f_blocks.saturating_sub(usage.f_bfree));
        let usable = used + u128::from(usage.f_bavail);
        let use_percent = if usable == 0 {
            0
        } else {
            (100 * used).div_ceil(usable)
        };

        let key = (
            is_tmpfs,
            source.clone(),
            kind.clone(),
            size_bytes,
            use_percent,
        );
        let group = groups.entry(key).or_insert_with(|| Filesystem {
            source: source.to_string_lossy().into_owned(),
            kind,
            size_bytes,
            free_bytes,
            use_percent,
            mountpoints: Vec::new(),
        });
        group.free_bytes = group.free_bytes.min(free_bytes);
        group
            .mountpoints
            .push(target.to_string_lossy().into_owned());
    }
    Ok((groups.into_values().collect(), skipped))
}
