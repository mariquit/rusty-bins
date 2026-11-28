// Copyright (c) 2026 John Anthony Mariquit <john@mariquit.com>
// SPDX-License-Identifier: Apache-2.0

mod mounts;
mod scan;
mod terminal;

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{CommandFactory, Parser, error::ErrorKind};
use serde::Serialize;

const COPYRIGHT: &str = "Copyright (c) 2026 John Anthony Mariquit <john@mariquit.com>";

#[derive(Parser)]
#[command(about, after_help = COPYRIGHT, args_override_self = true)]
struct Args {
    #[arg(value_name = "PATH", default_value = ".")]
    path: PathBuf,
    /// Rows per usage report (defaults: 10 files, 10 folders, 20 extensions).
    #[arg(long, allow_negative_numbers = true)]
    top: Option<i64>,
    /// Show extension breakdown.
    #[arg(long)]
    ext: bool,
    /// Write the report as JSON instead of tables.
    #[arg(long)]
    json: bool,
    /// Include tmpfs in the filesystem report.
    #[arg(long)]
    tmpfs: bool,
}

#[derive(Serialize)]
struct Report {
    filesystems: Vec<mounts::Filesystem>,
    summary: scan::Summary,
    top_files: Vec<scan::FileUsage>,
    top_folders: Vec<scan::FolderUsage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    extensions: Option<Vec<scan::ExtensionUsage>>,
}

fn run(args: Args) -> io::Result<()> {
    let mut output = io::stdout().lock();
    let terminal = terminal::Terminal::new();
    let filesystems = match mounts::read(args.tmpfs) {
        Ok((filesystems, skipped)) => {
            if !args.json {
                terminal.filesystems(&mut output, &filesystems)?;
                output.flush()?;
            }
            if skipped != 0 {
                eprintln!("Could not read space usage for {skipped} mountpoints.");
            }
            filesystems
        }
        Err(error) => {
            eprintln!("Filesystem space unavailable: {error}");
            Vec::new()
        }
    };
    let root = scan::absolute(&args.path)?;
    let usage = scan::collect(root, args.top, args.ext);
    let report = Report {
        filesystems,
        summary: usage.summary,
        top_files: usage.files,
        top_folders: usage.folders,
        extensions: usage.extensions,
    };
    if args.json {
        serde_json::to_writer_pretty(&mut output, &report)?;
        writeln!(output)?;
    } else {
        terminal.usage(&mut output, &report)?;
    }
    output.flush()
}

fn main() -> ExitCode {
    let args = match Args::try_parse() {
        Ok(args) => args,
        Err(error) if error.kind() == ErrorKind::DisplayHelp => {
            let _ = Args::command().write_long_help(&mut io::stdout().lock());
            return ExitCode::SUCCESS;
        }
        Err(_) => {
            let _ = Args::command().write_long_help(&mut io::stderr().lock());
            return ExitCode::from(2);
        }
    };
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("dura: {error}");
            ExitCode::FAILURE
        }
    }
}
