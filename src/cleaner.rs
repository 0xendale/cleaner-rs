use anyhow::Result;
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;

use crate::types::CleanTarget;

/// Delete all selected targets. Returns (bytes_freed, error_messages).
pub fn clean(targets: &[CleanTarget], dry_run: bool) -> Result<(u64, Vec<String>)> {
    let pb = ProgressBar::new(targets.len() as u64);
    pb.set_style(
        ProgressStyle::with_template(
            "  {spinner:.cyan} [{bar:40.green/dim}] {pos}/{len}  {msg}",
        )
        .unwrap()
        .progress_chars("█▉▊▋▌▍▎▏ ")
        .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]),
    );
    pb.enable_steady_tick(Duration::from_millis(80));

    let mut freed: u64 = 0;
    let mut errors: Vec<String> = Vec::new();

    for target in targets {
        let display = target
            .path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| target.path.display().to_string());

        pb.set_message(format!("Removing {display}"));

        if dry_run {
            freed += target.size_bytes;
        } else {
            match fs_extra::dir::remove(&target.path) {
                Ok(_) => {
                    freed += target.size_bytes;
                }
                Err(e) => {
                    errors.push(format!("{}: {e}", target.path.display()));
                }
            }
        }

        pb.inc(1);
    }

    pb.finish_and_clear();

    // Print per-item summary
    for target in targets {
        let status = if dry_run {
            "would remove".yellow()
        } else if errors.iter().any(|e| e.starts_with(&target.path.display().to_string())) {
            "failed".red()
        } else {
            "removed".green()
        };

        println!(
            "  {} {} {}  ({})",
            "•".dimmed(),
            status,
            target.path.display().to_string().dimmed(),
            humansize::format_size(target.size_bytes, humansize::BINARY).cyan()
        );
    }

    Ok((freed, errors))
}
