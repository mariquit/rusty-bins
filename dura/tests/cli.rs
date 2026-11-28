// Copyright (c) 2026 John Anthony Mariquit <john@mariquit.com>
// SPDX-License-Identifier: Apache-2.0

use std::fs;
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

fn dura() -> Command {
    Command::new(env!("CARGO_BIN_EXE_dura"))
}

fn allocated(path: &Path) -> u64 {
    fs::symlink_metadata(path).unwrap().blocks() * 512
}

#[test]
fn argument_errors_print_help_on_stderr() {
    let help = dura().arg("--help").output().unwrap();
    assert!(help.status.success());
    assert!(
        String::from_utf8_lossy(&help.stdout).contains("Copyright (c) 2026 John Anthony Mariquit")
    );
    for arguments in [&["--unknown"][..], &["--top"], &["--top", "bad"]] {
        let error = dura().args(arguments).output().unwrap();
        assert_eq!(error.status.code(), Some(2));
        assert!(error.stdout.is_empty());
        assert_eq!(error.stderr, help.stdout);
    }
}

#[test]
fn json_reports_direct_folder_usage_and_full_tree_total() {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path();
    let child = root.join("child");
    let nested = child.join("nested");
    fs::create_dir_all(&nested).unwrap();
    let file = nested.join("file.txt");
    let link = nested.join("link.txt");
    let alias = root.join("alias");
    fs::write(&file, [b'x'; 4096]).unwrap();
    fs::hard_link(&file, &link).unwrap();
    symlink(&child, &alias).unwrap();

    let result = dura()
        .args(["--json", "--ext"])
        .arg(root)
        .env("PATH", "")
        .env("FORCE_COLOR", "1")
        .output()
        .unwrap();
    assert!(result.status.success());
    let report: Value = serde_json::from_slice(&result.stdout).unwrap();
    let root_usage = allocated(root) + allocated(&alias);
    let child_usage = allocated(&child);
    assert_eq!(
        report["summary"],
        json!({
            "path": root,
            "file_count": 2,
            "total_allocated_bytes": root_usage + child_usage + allocated(&nested) + allocated(&file),
            "skipped_entries": 0,
        })
    );
    let folders = report["top_folders"].as_array().unwrap();
    assert_eq!(folders.len(), 2);
    assert!(folders.contains(&json!({"path": root, "allocated_bytes": root_usage})));
    assert!(folders.contains(&json!({"path": child, "allocated_bytes": child_usage})));
    assert_eq!(
        report["extensions"],
        json!([{"extension": ".txt", "size_bytes": 8192}])
    );
    assert_eq!(
        report["top_files"],
        json!([
            {"path": link, "size_bytes": 4096},
            {"path": file, "size_bytes": 4096},
        ])
    );
    assert!(
        report["filesystems"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["type"] != "tmpfs")
    );
}
