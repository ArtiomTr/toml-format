use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::{Parser, ValueEnum};
use similar::TextDiff;

#[derive(Parser)]
#[command(name = "toml-format", version, about = "An opinionated TOML formatter")]
struct Cli {
    /// Files or directories to format (reads stdin if empty)
    files: Vec<PathBuf>,

    /// Check if files are formatted (exit 1 if not)
    #[arg(short, long)]
    check: bool,

    /// Print unified diff instead of writing files
    #[arg(short, long)]
    diff: bool,

    /// List files that would be changed
    #[arg(short, long)]
    list_different: bool,

    /// Filename hint when reading from stdin
    #[arg(long)]
    stdin_filename: Option<PathBuf>,

    /// Path to config file
    #[arg(long)]
    config: Option<PathBuf>,

    /// Color output
    #[arg(long, default_value = "auto")]
    color: ColorChoice,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Suppress non-error output
    #[arg(short, long)]
    quiet: bool,
}

#[derive(Clone, ValueEnum)]
enum ColorChoice {
    Auto,
    Always,
    Never,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: &Cli) -> Result<ExitCode> {
    if cli.files.is_empty() {
        return run_stdin(cli);
    }

    let paths = collect_paths(&cli.files)?;
    if paths.is_empty() {
        bail!("no .toml files found");
    }

    let mut has_diff = false;
    for path in &paths {
        let source = fs::read_to_string(path)
            .with_context(|| format!("failed to read {}", path.display()))?;

        let formatted = format_toml(&source, Some(path))?;

        if source == formatted {
            if cli.verbose && !cli.quiet {
                eprintln!("{} (unchanged)", path.display());
            }
            continue;
        }

        has_diff = true;

        if cli.list_different {
            println!("{}", path.display());
        }

        if cli.diff {
            print_diff(path, &source, &formatted);
        }

        if !cli.check && !cli.diff && !cli.list_different {
            fs::write(path, &formatted)
                .with_context(|| format!("failed to write {}", path.display()))?;
            if !cli.quiet {
                eprintln!("formatted {}", path.display());
            }
        }
    }

    if cli.check && has_diff {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn run_stdin(cli: &Cli) -> Result<ExitCode> {
    let mut source = String::new();
    io::stdin()
        .read_to_string(&mut source)
        .context("failed to read stdin")?;

    let filename = cli.stdin_filename.as_deref();
    let formatted = format_toml(&source, filename)?;

    if cli.check {
        if source != formatted {
            return Ok(ExitCode::from(1));
        }
        return Ok(ExitCode::SUCCESS);
    }

    if cli.diff {
        let name = filename
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "<stdin>".to_string());
        print_diff(Path::new(&name), &source, &formatted);
        return Ok(ExitCode::SUCCESS);
    }

    io::stdout()
        .write_all(formatted.as_bytes())
        .context("failed to write stdout")?;

    Ok(ExitCode::SUCCESS)
}

fn collect_paths(inputs: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    for input in inputs {
        if input.is_dir() {
            let pattern = format!("{}/**/*.toml", input.display());
            for entry in glob::glob(&pattern)? {
                paths.push(entry?);
            }
        } else if input.to_string_lossy().contains('*') {
            for entry in glob::glob(&input.to_string_lossy())? {
                paths.push(entry?);
            }
        } else {
            if !input.exists() {
                bail!("file not found: {}", input.display());
            }
            paths.push(input.clone());
        }
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}

fn format_toml(source: &str, _filename: Option<&Path>) -> Result<String> {
    // TODO: implement custom formatter per spec/v0/formatting.md
    // For now, pass through unchanged
    Ok(source.to_string())
}

fn print_diff(path: &Path, original: &str, formatted: &str) {
    let diff = TextDiff::from_lines(original, formatted);
    let display = path.display();
    for hunk in diff
        .unified_diff()
        .header(&format!("a/{display}"), &format!("b/{display}"))
        .iter_hunks()
    {
        println!("{hunk}");
    }
}
