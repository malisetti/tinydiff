use anyhow::{Context, Result};
use clap::Parser;
use std::fs;
use std::io::{self, Read};
use tinydiff::{parse_diff, render};

#[derive(Parser, Debug)]
#[command(name = "tinydiff", version = "0.1.0", about = "Compact git diff renderer")]
struct Cli {
    /// Keep at most N lines of context around each change (default 1)
    #[arg(long = "collapse", default_value_t = 1)]
    collapse: usize,

    /// Print only file paths that changed
    #[arg(long = "files-only")]
    files_only: bool,

    /// Disable ANSI color escapes
    #[arg(long = "no-color")]
    no_color: bool,

    /// Diff file paths (stdin when omitted)
    #[arg(value_name = "PATH")]
    paths: Vec<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let input = read_input(&cli.paths)?;
    let files = parse_diff(&input);
    let color = !cli.no_color && atty::is(atty::Stream::Stdout);
    print!("{}", render(&files, cli.collapse, color, cli.files_only));
    Ok(())
}

fn read_input(paths: &[String]) -> Result<String> {
    if paths.is_empty() {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .context("read diff from stdin")?;
        return Ok(buf);
    }

    let mut combined = String::new();
    for path in paths {
        let piece = fs::read_to_string(path).with_context(|| format!("read diff file {path}"))?;
        combined.push_str(&piece);
        if !piece.ends_with('\n') {
            combined.push('\n');
        }
    }
    Ok(combined)
}
