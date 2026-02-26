mod scanner;
mod cleaner;
mod ui;
mod types;
mod system_caches;

use anyhow::Result;
use clap::Parser;
use colored::*;
use std::path::PathBuf;

use types::CleanTarget;
use ui::{print_banner, print_summary_table};

/// cleaner-rs: Reclaim disk space by removing build artifacts and dependency folders
#[derive(Parser, Debug)]
#[command(
    name = "cleaner-rs",
    version = "0.1.0",
    about = "🧹 Reclaim disk space by cleaning build artifacts and dependency folders",
    long_about = None
)]
pub struct Cli {
    /// Directories to scan (defaults to current directory)
    #[arg(value_name = "DIRS", default_values = ["."])]
    pub dirs: Vec<PathBuf>,

    /// Simulate cleaning without deleting anything
    #[arg(long, short = 'n')]
    pub dry_run: bool,

    /// Minimum age in days for a folder to be considered stale (default: 14)
    #[arg(long, default_value = "14")]
    pub min_age: u64,

    /// Also scan system-level caches (Cargo registry, Docker, Xcode DerivedData)
    #[arg(long)]
    pub system: bool,

    /// Output results as JSON
    #[arg(long)]
    pub json: bool,

    /// Skip interactive prompt and clean all detected targets automatically (use with caution!)
    #[arg(long)]
    pub yes: bool,

    /// Maximum directory depth to scan
    #[arg(long, default_value = "8")]
    pub max_depth: usize,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    print_banner();

    if cli.dry_run {
        println!("{}", "  ⚠  DRY RUN MODE — No files will be deleted\n".yellow().bold());
    }

    // ── 1. SCAN ──────────────────────────────────────────────────────────────
    let scan_pb = ui::make_scan_spinner("Scanning directories...");

    let mut targets: Vec<CleanTarget> = scanner::scan(&cli.dirs, cli.min_age, cli.max_depth)?;

    if cli.system {
        scan_pb.set_message("Scanning system caches...");
        let mut sys = system_caches::detect_system_caches(cli.min_age)?;
        targets.append(&mut sys);
    }

    scan_pb.finish_with_message(format!("Scan complete — {} candidate(s) found", targets.len()));

    if targets.is_empty() {
        println!("\n{}", "✅  Nothing to clean. Your workspace is already tidy!".green().bold());
        return Ok(());
    }

    // ── 2. REPORT ────────────────────────────────────────────────────────────
    println!();
    print_summary_table(&targets);
    println!();

    if cli.json {
        println!("{}", serde_json::to_string_pretty(&targets)?);
        return Ok(());
    }

    // ── 3. INTERACTIVE CONFIRM ────────────────────────────────────────────────
    let selected: Vec<CleanTarget> = if cli.yes {
        targets
    } else {
        ui::multi_select_targets(targets)?
    };

    if selected.is_empty() {
        println!("\n{}", "No targets selected. Nothing was deleted.".dimmed());
        return Ok(());
    }

    let total_bytes: u64 = selected.iter().map(|t| t.size_bytes).sum();
    println!(
        "\n  Selected {} target(s) — {} will be freed\n",
        selected.len().to_string().cyan().bold(),
        humansize::format_size(total_bytes, humansize::BINARY).green().bold()
    );

    // ── 4. CLEAN ─────────────────────────────────────────────────────────────
    let (freed, errors) = cleaner::clean(&selected, cli.dry_run)?;

    println!();
    if cli.dry_run {
        println!(
            "{}  Dry run complete. Would have freed {}.",
            "✔".green().bold(),
            humansize::format_size(freed, humansize::BINARY).green().bold()
        );
    } else {
        println!(
            "{}  Done! Freed {}.",
            "✔".green().bold(),
            humansize::format_size(freed, humansize::BINARY).green().bold()
        );
    }

    if !errors.is_empty() {
        eprintln!("\n{} {} error(s) encountered:", "⚠".yellow(), errors.len());
        for e in &errors {
            eprintln!("  • {}", e.red());
        }
    }

    Ok(())
}
