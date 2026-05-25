#![forbid(unsafe_code)]

use std::fmt::Write as _;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffFile {
    pub old_path: Option<String>,
    pub new_path: Option<String>,
    pub hunks: Vec<Hunk>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    pub header: String,
    pub lines: Vec<DiffLine>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffLine {
    Context(String),
    Removed(String),
    Added(String),
}

pub fn parse_diff(input: &str) -> Vec<DiffFile> {
    let mut files = Vec::new();
    let mut current: Option<DiffFile> = None;
    let mut current_hunk: Option<Hunk> = None;

    for line in input.lines() {
        if line.starts_with("diff --git ") {
            if let Some(hunk) = current_hunk.take() {
                if let Some(file) = current.as_mut() {
                    file.hunks.push(hunk);
                }
            }
            if let Some(file) = current.take() {
                files.push(file);
            }
            let (old_path, new_path) = parse_git_paths(line);
            current = Some(DiffFile {
                old_path,
                new_path,
                hunks: Vec::new(),
            });
            continue;
        }

        let Some(file) = current.as_mut() else {
            continue;
        };

        if line.starts_with("--- ") {
            file.old_path = Some(line[4..].to_string());
            continue;
        }
        if line.starts_with("+++ ") {
            file.new_path = Some(line[4..].to_string());
            continue;
        }
        if line.starts_with("@@ ") {
            if let Some(hunk) = current_hunk.take() {
                file.hunks.push(hunk);
            }
            current_hunk = Some(Hunk {
                header: line.to_string(),
                lines: Vec::new(),
            });
            continue;
        }

        let Some(hunk) = current_hunk.as_mut() else {
            continue;
        };

        if let Some(rest) = line.strip_prefix(' ') {
            hunk.lines.push(DiffLine::Context(rest.to_string()));
        } else if let Some(rest) = line.strip_prefix('-') {
            hunk.lines.push(DiffLine::Removed(rest.to_string()));
        } else if let Some(rest) = line.strip_prefix('+') {
            hunk.lines.push(DiffLine::Added(rest.to_string()));
        }
    }

    if let Some(hunk) = current_hunk.take() {
        if let Some(file) = current.as_mut() {
            file.hunks.push(hunk);
        }
    }
    if let Some(file) = current.take() {
        files.push(file);
    }

    files
}

fn parse_git_paths(line: &str) -> (Option<String>, Option<String>) {
    let rest = line.strip_prefix("diff --git ").unwrap_or(line);
    let mut parts = rest.split_whitespace();
    let old = parts.next().map(|p| p.strip_prefix("a/").unwrap_or(p).to_string());
    let new = parts.next().map(|p| p.strip_prefix("b/").unwrap_or(p).to_string());
    (old, new)
}

pub fn render(files: &[DiffFile], collapse: usize, color: bool, files_only: bool) -> String {
    if files_only {
        let mut out = String::new();
        for file in files {
            let path = file
                .new_path
                .as_deref()
                .or(file.old_path.as_deref())
                .unwrap_or("unknown");
            let path = path.strip_prefix("b/").or_else(|| path.strip_prefix("a/")).unwrap_or(path);
            writeln!(out, "{path}").ok();
        }
        return out;
    }

    let mut out = String::new();
    for file in files {
        let path = display_path(file);
        write_file_header(&mut out, &path, color);
        for hunk in &file.hunks {
            write_hunk_header(&mut out, &hunk.header, color);
            render_collapsed_hunk(&mut out, &hunk.lines, collapse, color);
        }
        if !out.ends_with('\n') {
            out.push('\n');
        }
    }
    out
}

fn display_path(file: &DiffFile) -> String {
    let path = file
        .new_path
        .as_deref()
        .or(file.old_path.as_deref())
        .unwrap_or("unknown");
    path.strip_prefix("b/")
        .or_else(|| path.strip_prefix("a/"))
        .unwrap_or(path)
        .to_string()
}

fn write_file_header(out: &mut String, path: &str, color: bool) {
    if color {
        let _ = write!(out, "\x1b[1;36m── {path} ──\x1b[0m\n");
    } else {
        let _ = writeln!(out, "── {path} ──");
    }
}

fn write_hunk_header(out: &mut String, header: &str, color: bool) {
    if color {
        let _ = write!(out, "\x1b[2m{header}\x1b[0m\n");
    } else {
        let _ = writeln!(out, "{header}");
    }
}

fn render_collapsed_hunk(out: &mut String, lines: &[DiffLine], collapse: usize, color: bool) {
    let keep = select_line_indices(lines, collapse);
    let mut idx = 0;
    while idx < lines.len() {
        if keep.contains(&idx) {
            write_diff_line(out, &lines[idx], color);
            idx += 1;
            continue;
        }
        let start = idx;
        while idx < lines.len() && !keep.contains(&idx) {
            idx += 1;
        }
        let hidden = idx - start;
        if hidden > 0 {
            write_omission(out, hidden, color);
        }
    }
}

fn select_line_indices(lines: &[DiffLine], collapse: usize) -> Vec<usize> {
    let mut interesting = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if matches!(line, DiffLine::Removed(_) | DiffLine::Added(_)) {
            interesting.push(i);
        }
    }
    if interesting.is_empty() {
        return (0..lines.len()).collect();
    }

    let mut keep = Vec::new();
    for &center in &interesting {
        let start = center.saturating_sub(collapse);
        let end = (center + collapse).min(lines.len().saturating_sub(1));
        for i in start..=end {
            if !keep.contains(&i) {
                keep.push(i);
            }
        }
    }
    keep.sort_unstable();
    keep
}

fn write_omission(out: &mut String, count: usize, color: bool) {
    let msg = if count == 1 {
        "⋮ 1 line hidden".to_string()
    } else {
        format!("⋮ {count} lines hidden")
    };
    if color {
        let _ = writeln!(out, "\x1b[90m{msg}\x1b[0m");
    } else {
        let _ = writeln!(out, "{msg}");
    }
}

fn write_diff_line(out: &mut String, line: &DiffLine, color: bool) {
    match line {
        DiffLine::Context(text) => {
            let _ = writeln!(out, " {text}");
        }
        DiffLine::Removed(text) => {
            if color {
                let _ = writeln!(out, "\x1b[31m-{text}\x1b[0m");
            } else {
                let _ = writeln!(out, "-{text}");
            }
        }
        DiffLine::Added(text) => {
            if color {
                let _ = writeln!(out, "\x1b[32m+{text}\x1b[0m");
            } else {
                let _ = writeln!(out, "+{text}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_three_files() {
        let input = include_str!("../tests/fixtures/mock.diff");
        let files = parse_diff(input);
        assert_eq!(files.len(), 3);
        assert_eq!(files[0].new_path.as_deref(), Some("b/src/a.rs"));
    }
}
