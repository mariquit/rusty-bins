// Copyright (c) 2026 John Anthony Mariquit <john@mariquit.com>
// SPDX-License-Identifier: Apache-2.0

use std::collections::{HashMap, HashSet};
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;
use walkdir::WalkDir;

#[derive(Serialize)]
pub(crate) struct Summary {
    pub path: String,
    pub file_count: usize,
    pub total_allocated_bytes: u128,
    pub skipped_entries: usize,
}

#[derive(Serialize)]
pub(crate) struct FileUsage {
    pub path: String,
    pub size_bytes: u64,
}

#[derive(Serialize)]
pub(crate) struct FolderUsage {
    pub path: String,
    pub allocated_bytes: u128,
}

#[derive(Serialize)]
pub(crate) struct ExtensionUsage {
    pub extension: String,
    pub size_bytes: u128,
}

pub(crate) fn absolute(path: &Path) -> io::Result<PathBuf> {
    let input = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()?.join(path)
    };
    let mut normalized = PathBuf::from("/");
    for component in input.components() {
        match component {
            Component::Normal(name) => normalized.push(name),
            Component::ParentDir => {
                normalized.pop();
            }
            _ => {}
        }
    }
    Ok(normalized)
}

fn extension(name: &OsStr) -> String {
    let bytes = name.as_bytes();
    if let Some(dot) = bytes.iter().rposition(|&byte| byte == b'.')
        && bytes[..dot].iter().any(|&byte| byte != b'.')
    {
        return String::from_utf8_lossy(&bytes[dot..]).to_lowercase();
    }
    "(none)".into()
}

fn limit(len: usize, top: Option<i64>, default: usize) -> usize {
    match top {
        Some(value) if value < 0 => {
            len.saturating_sub(value.unsigned_abs().try_into().unwrap_or(usize::MAX))
        }
        Some(value) => value.try_into().unwrap_or(usize::MAX),
        None => default,
    }
}

pub(crate) struct Usage {
    pub summary: Summary,
    pub files: Vec<FileUsage>,
    pub folders: Vec<FolderUsage>,
    pub extensions: Option<Vec<ExtensionUsage>>,
}

pub(crate) fn collect(root: PathBuf, top: Option<i64>, show_extensions: bool) -> Usage {
    let mut summary = Summary {
        path: root.to_string_lossy().into_owned(),
        file_count: 0,
        total_allocated_bytes: 0,
        skipped_entries: 0,
    };
    let mut files = Vec::new();
    let mut folders = HashMap::<PathBuf, u128>::new();
    let mut extensions = Vec::<ExtensionUsage>::new();
    let mut extension_indices = HashMap::new();
    let mut counted_links = HashSet::new();

    if fs::symlink_metadata(&root).is_ok_and(|metadata| metadata.is_dir()) {
        for entry in WalkDir::new(&root).follow_root_links(false) {
            let Ok(entry) = entry else {
                summary.skipped_entries += 1;
                continue;
            };
            let Ok(metadata) = entry.metadata() else {
                summary.skipped_entries += 1;
                continue;
            };
            let path = entry.path();
            if metadata.is_file() {
                files.push((metadata.len(), path.to_path_buf()));
                if show_extensions {
                    let ext = extension(entry.file_name());
                    let index = *extension_indices
                        .entry(ext.clone())
                        .or_insert(extensions.len());
                    if index == extensions.len() {
                        extensions.push(ExtensionUsage {
                            extension: ext,
                            size_bytes: 0,
                        });
                    }
                    extensions[index].size_bytes += u128::from(metadata.len());
                }
            }

            if !metadata.is_dir()
                && metadata.nlink() > 1
                && !counted_links.insert((metadata.dev(), metadata.ino()))
            {
                continue;
            }
            let allocated = u128::from(metadata.blocks()) * 512;
            summary.total_allocated_bytes += allocated;
            if metadata.is_dir() && entry.depth() <= 1 {
                *folders.entry(path.to_path_buf()).or_default() += allocated;
            } else if !metadata.is_dir()
                && entry.depth() <= 2
                && let Some(parent) = path.parent()
            {
                *folders.entry(parent.to_path_buf()).or_default() += allocated;
            }
        }
    } else {
        summary.skipped_entries = 1;
    }

    summary.file_count = files.len();
    let file_limit = limit(files.len(), top, 10);
    files.sort_unstable_by(|left, right| {
        (right.0, right.1.as_os_str()).cmp(&(left.0, left.1.as_os_str()))
    });
    let mut folders: Vec<_> = folders
        .into_iter()
        .map(|(path, bytes)| (bytes, path))
        .collect();
    let folder_limit = limit(folders.len(), top, 10);
    folders.sort_unstable_by(|left, right| {
        (right.0, right.1.as_os_str()).cmp(&(left.0, left.1.as_os_str()))
    });
    extensions.sort_by_key(|row| std::cmp::Reverse(row.size_bytes));
    extensions.truncate(limit(extensions.len(), top, 20));

    Usage {
        summary,
        files: files
            .into_iter()
            .take(file_limit)
            .map(|(size_bytes, path)| FileUsage {
                path: path.to_string_lossy().into_owned(),
                size_bytes,
            })
            .collect(),
        folders: folders
            .into_iter()
            .take(folder_limit)
            .map(|(allocated_bytes, path)| FolderUsage {
                path: path.to_string_lossy().into_owned(),
                allocated_bytes,
            })
            .collect(),
        extensions: show_extensions.then_some(extensions),
    }
}
