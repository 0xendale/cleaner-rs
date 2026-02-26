use anyhow::Result;
use colored::*;
use dialoguer::{theme::ColorfulTheme, MultiSelect};
use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;

use crate::types::CleanTarget;

pub fn print_banner() {
    println!(
        "\n{}",
        r#"
  ╔═══════════════════════════════════════════╗
  ║   🧹  cleaner-rs  —  disk space reclaimer ║
  ╚═══════════════════════════════════════════╝"#
            .cyan()
            .bold()
    );
    println!();
}

pub fn make_scan_spinner(msg: &str) -> ProgressBar {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::with_template("  {spinner:.cyan}  {msg}")
            .unwrap()
            .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]),
    );
    pb.set_message(msg.to_string());
    pb.enable_steady_tick(Duration::from_millis(80));
    pb
}

/// Print a summary table of all discovered targets.
pub fn print_summary_table(targets: &[CleanTarget]) {
    let total_bytes: u64 = targets.iter().map(|t| t.size_bytes).sum();
    let stale_count = targets.iter().filter(|t| t.is_stale).count();

    println!(
        "  Found {} candidate(s) — {} total  ({} stale)\n",
        targets.len().to_string().cyan().bold(),
        humansize::format_size(total_bytes, humansize::BINARY)
            .green()
            .bold(),
        stale_count.to_string().yellow()
    );

    // Header
    println!(
        "  {:<3}  {:<6}  {:<18}  {:<10}  {:>9}  {}",
        "#".dimmed(),
        "STALE".dimmed(),
        "TYPE".dimmed(),
        "SIZE".dimmed(),
        "AGE".dimmed(),
        "PATH".dimmed(),
    );
    println!("  {}", "─".repeat(90).dimmed());

    for (i, t) in targets.iter().enumerate() {
        let stale_marker = if t.is_stale {
            "  ●".yellow().to_string()
        } else {
            "   ".to_string()
        };

        println!(
            "  {:<3}  {}  {icon} {kind:<16}  {size:<10}  {age:>6} days  {path}",
            (i + 1).to_string().dimmed(),
            stale_marker,
            icon = t.kind.icon(),
            kind = t.kind.label(),
            size = humansize::format_size(t.size_bytes, humansize::BINARY)
                .green()
                .to_string(),
            age = t.age_days,
            path = t.path.display().to_string().dimmed(),
        );
    }

    println!("  {}", "─".repeat(90).dimmed());
    println!(
        "  {:<3}  {:<6}  {:<18}  {}",
        "",
        "",
        "TOTAL",
        humansize::format_size(total_bytes, humansize::BINARY)
            .green()
            .bold()
    );
}

/// Show a multi-select checkbox list and return the chosen targets.
pub fn multi_select_targets(targets: Vec<CleanTarget>) -> Result<Vec<CleanTarget>> {
    println!("  {} Select targets to clean (SPACE = toggle, ENTER = confirm, 'a' = all)\n", "→".cyan().bold());

    let items: Vec<String> = targets.iter().map(|t| t.display_label()).collect();

    // Pre-select stale targets
    let defaults: Vec<bool> = targets.iter().map(|t| t.is_stale).collect();

    let theme = ColorfulTheme::default();
    let selections = MultiSelect::with_theme(&theme)
        .with_prompt("  Choose folders to delete")
        .items(&items)
        .defaults(&defaults)
        .interact()?;

    let selected = selections
        .into_iter()
        .map(|i| targets[i].clone())
        .collect();

    Ok(selected)
}
