// Copyright (c) 2026 John Anthony Mariquit <john@mariquit.com>
// SPDX-License-Identifier: Apache-2.0

use std::env;
use std::io::{self, IsTerminal, Write};

use unicode_width::UnicodeWidthChar;

use crate::{Report, mounts::Filesystem};

const BORDER: &str = "38;2;77;77;77";
const ROW: &str = "38;2;153;153;153";
const BLUE: &str = "38;2;135;206;250";
const AMBER: &str = "38;2;255;191;0";
const RED: &str = "31";
const GREEN: &str = "32";
const CYAN: &str = "36";
const MAGENTA: &str = "35";

pub(crate) struct Terminal {
    color: bool,
    width: Option<usize>,
}

type Cell = Vec<(String, &'static str)>;

fn cell(value: impl Into<String>) -> Cell {
    vec![(value.into(), ROW)]
}

fn literal(value: &str) -> String {
    value
        .chars()
        .flat_map(|character| {
            if character.is_control() {
                character
                    .escape_default()
                    .to_string()
                    .chars()
                    .collect::<Vec<_>>()
            } else {
                vec![character]
            }
        })
        .collect()
}

fn human(bytes: u128) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    for unit in ["KB", "MB", "GB", "TB", "PB", "EB"] {
        value /= 1024.0;
        if value < 1024.0 || unit == "EB" {
            return format!("{value:.1} {unit}");
        }
    }
    unreachable!()
}

fn count(value: usize) -> String {
    let digits = value.to_string();
    let mut result = String::new();
    for (index, digit) in digits.char_indices() {
        if index != 0 && (digits.len() - index).is_multiple_of(3) {
            result.push(',');
        }
        result.push(digit);
    }
    result
}

fn mountpoints(paths: &[String]) -> Cell {
    let mut segments = cell("[");
    for (index, path) in paths.iter().enumerate() {
        if index != 0 {
            segments.push((", ".into(), ROW));
        }
        let quote = if path.contains('\'') && !path.contains('"') {
            '"'
        } else {
            '\''
        };
        let escaped = literal(
            &path
                .replace('\\', "\\\\")
                .replace(quote, &format!("\\{quote}")),
        );
        segments.push((quote.to_string(), ROW));
        segments.push((escaped, BLUE));
        segments.push((quote.to_string(), ROW));
    }
    segments.push(("]".into(), ROW));
    segments
}

fn sized(bytes: u128) -> Cell {
    let color = match bytes {
        n if n >= 100 * 1024u128.pow(3) => RED,
        n if n >= 20 * 1024u128.pow(3) => AMBER,
        _ => ROW,
    };
    vec![(human(bytes), color)]
}

fn segment_width(text: &str) -> usize {
    text.chars()
        .map(|character| character.width().unwrap_or(0))
        .sum()
}

fn wrap(cell: &Cell, width: usize) -> Vec<(Cell, usize)> {
    let mut lines = vec![(Vec::<(String, &'static str)>::new(), 0)];
    for (segment, color) in cell {
        for character in segment.chars() {
            let character_width = character.width().unwrap_or(0);
            if lines.last().unwrap().1 + character_width > width {
                lines.push((Vec::new(), 0));
            }
            let (segments, line_width) = lines.last_mut().unwrap();
            if let Some((text, _)) = segments.last_mut().filter(|(_, style)| style == color) {
                text.push(character);
            } else {
                segments.push((character.to_string(), color));
            }
            *line_width += character_width;
        }
    }
    lines
}

impl Terminal {
    pub(crate) fn new() -> Self {
        let terminal = io::stdout();
        Self {
            color: Self::color_enabled(terminal.is_terminal()),
            width: env::var("COLUMNS")
                .ok()
                .and_then(|value| value.parse().ok())
                .filter(|&width| width > 0)
                .or_else(|| {
                    rustix::termios::tcgetwinsize(&terminal)
                        .ok()
                        .map(|size| usize::from(size.ws_col))
                        .filter(|&width| width > 0)
                }),
        }
    }

    fn color_enabled(is_terminal: bool) -> bool {
        env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
            && (env::var_os("FORCE_COLOR").is_some_and(|value| value != "0")
                || (is_terminal && env::var_os("TERM").is_none_or(|value| value != "dumb")))
    }

    fn styled(&self, output: &mut impl Write, text: &str, style: &str) -> io::Result<()> {
        if self.color {
            write!(output, "\x1b[{style}m{text}\x1b[0m")
        } else {
            write!(output, "{text}")
        }
    }

    fn table<W: Write>(
        &self,
        output: &mut W,
        title: &str,
        headers: &[&str],
        numeric: &[usize],
        rows: Vec<Vec<Cell>>,
    ) -> io::Result<()> {
        self.styled(output, title, MAGENTA)?;
        writeln!(output)?;
        let mut widths: Vec<_> = headers.iter().map(|header| segment_width(header)).collect();
        for row in &rows {
            for (width, cell) in widths.iter_mut().zip(row) {
                *width = (*width).max(cell.iter().map(|(text, _)| segment_width(text)).sum());
            }
        }
        if let Some(max) = self.width {
            let mut excess =
                (widths.iter().sum::<usize>() + 3 * widths.len() + 1).saturating_sub(max);
            while excess > 0 {
                let widest = widths
                    .iter()
                    .enumerate()
                    .filter(|(index, width)| {
                        !numeric.contains(index) && **width > segment_width(headers[*index])
                    })
                    .max_by_key(|(_, width)| **width);
                let Some((index, _)) = widest else { break };
                widths[index] -= 1;
                excess -= 1;
            }
        }
        let rule = |output: &mut W, left, join, right| {
            let bars: Vec<_> = widths.iter().map(|width| "─".repeat(width + 2)).collect();
            self.styled(output, &format!("{left}{}{right}", bars.join(join)), BORDER)?;
            writeln!(output)
        };
        rule(output, '╭', "┬", '╮')?;
        let heading = headers
            .iter()
            .map(|value| vec![(value.to_string(), "1")])
            .collect::<Vec<_>>();
        for (index, row) in std::iter::once(&heading).chain(&rows).enumerate() {
            if index > 0 {
                rule(output, '├', "┼", '┤')?;
            }
            let cells: Vec<_> = row
                .iter()
                .zip(&widths)
                .map(|(cell, &width)| wrap(cell, width))
                .collect();
            let height = cells.iter().map(Vec::len).max().unwrap_or(0);
            for line in 0..height {
                for (column, cell) in cells.iter().enumerate() {
                    self.styled(output, "│", BORDER)?;
                    let content = cell.get(line);
                    let padding =
                        widths[column].saturating_sub(content.map_or(0, |(_, width)| *width));
                    write!(output, " ")?;
                    if numeric.contains(&column) {
                        write!(output, "{:padding$}", "")?;
                    }
                    if let Some((segments, _)) = content {
                        for (text, style) in segments {
                            self.styled(output, text, style)?;
                        }
                    }
                    if !numeric.contains(&column) {
                        write!(output, "{:padding$}", "")?;
                    }
                    write!(output, " ")?;
                }
                self.styled(output, "│", BORDER)?;
                writeln!(output)?;
            }
        }
        rule(output, '╰', "┴", '╯')
    }

    pub(crate) fn filesystems(
        &self,
        output: &mut impl Write,
        filesystems: &[Filesystem],
    ) -> io::Result<()> {
        writeln!(output)?;
        let rows = filesystems
            .iter()
            .map(|fs| {
                vec![
                    cell(literal(&fs.source)),
                    cell(literal(&fs.kind)),
                    cell(human(fs.size_bytes)),
                    vec![(
                        format!("{}%", fs.use_percent),
                        if fs.use_percent > 90 { RED } else { GREEN },
                    )],
                    cell(human(fs.free_bytes)),
                    mountpoints(&fs.mountpoints),
                ]
            })
            .collect();
        self.table(
            output,
            "Filesystem:",
            &["Source", "Type", "Size", "Use %", "Free", "Mountpoints"],
            &[2, 3, 4],
            rows,
        )
    }

    pub(crate) fn usage(&self, output: &mut impl Write, report: &Report) -> io::Result<()> {
        let summary = &report.summary;
        writeln!(output)?;
        for (label, value) in [
            ("Path", literal(&summary.path)),
            ("Files", count(summary.file_count)),
            ("Total size", human(summary.total_allocated_bytes)),
        ] {
            write!(output, "{label}: ")?;
            self.styled(output, &value, CYAN)?;
            writeln!(output)?;
        }
        if summary.skipped_entries != 0 {
            output.flush()?;
            let stderr = io::stderr();
            let style = Self {
                color: Self::color_enabled(stderr.is_terminal()),
                width: None,
            };
            let mut warning = stderr.lock();
            write!(warning, "Skipped: ")?;
            style.styled(&mut warning, &count(summary.skipped_entries), RED)?;
            writeln!(warning, " unreadable entries")?;
        }

        for (name, rows) in [
            (
                "Files",
                report
                    .top_files
                    .iter()
                    .map(|row| vec![sized(row.size_bytes.into()), cell(literal(&row.path))])
                    .collect::<Vec<_>>(),
            ),
            (
                "Folders",
                report
                    .top_folders
                    .iter()
                    .map(|row| vec![sized(row.allocated_bytes), cell(literal(&row.path))])
                    .collect(),
            ),
        ] {
            writeln!(output)?;
            self.table(
                output,
                &format!("Top {} {name}:", rows.len()),
                &["Size", "Path"],
                &[0],
                rows,
            )?;
        }
        if let Some(extensions) = &report.extensions {
            writeln!(output)?;
            let rows = extensions
                .iter()
                .map(|row| vec![cell(human(row.size_bytes)), cell(literal(&row.extension))])
                .collect();
            self.table(output, "File Types:", &["Size", "Extension"], &[0], rows)?;
        }
        Ok(())
    }
}
