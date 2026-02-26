/// Detect well-known system-level caches that contribute to "System Data" bloat.
/// These are not found by directory-name scanning since they live outside project dirs.
use anyhow::Result;
use std::path::PathBuf;

use crate::scanner::{dir_size, folder_age_days};
use crate::types::{CleanTarget, TargetKind};

pub fn detect_system_caches(min_age_days: u64) -> Result<Vec<CleanTarget>> {
    let mut targets = Vec::new();

    // ── Cargo registry ───────────────────────────────────────────────────────
    if let Some(home) = dirs::home_dir() {
        let cargo_registry = home.join(".cargo").join("registry");
        if cargo_registry.exists() {
            push_target(
                &mut targets,
                cargo_registry,
                TargetKind::CargoRegistry,
                min_age_days,
            );
        }

        // ── Cargo git checkouts ───────────────────────────────────────────────
        let cargo_git = home.join(".cargo").join("git");
        if cargo_git.exists() {
            push_target(
                &mut targets,
                cargo_git,
                TargetKind::CargoRegistry,
                min_age_days,
            );
        }

        // ── Gradle user cache ─────────────────────────────────────────────────
        let gradle_cache = home.join(".gradle").join("caches");
        if gradle_cache.exists() {
            push_target(
                &mut targets,
                gradle_cache,
                TargetKind::GradleCache,
                min_age_days,
            );
        }

        // ── Maven local repository ────────────────────────────────────────────
        let maven_repo = home.join(".m2").join("repository");
        if maven_repo.exists() {
            push_target(
                &mut targets,
                maven_repo,
                TargetKind::MavenCache,
                min_age_days,
            );
        }

        // ── Xcode DerivedData (macOS) ─────────────────────────────────────────
        let derived_data = home
            .join("Library")
            .join("Developer")
            .join("Xcode")
            .join("DerivedData");
        if derived_data.exists() {
            // Each sub-folder is an individual project; add them separately
            if let Ok(entries) = std::fs::read_dir(&derived_data) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        push_target(&mut targets, path, TargetKind::XcodeDerivedData, min_age_days);
                    }
                }
            }
        }

        // ── npm global cache ──────────────────────────────────────────────────
        let npm_cache = home.join(".npm").join("_cacache");
        if npm_cache.exists() {
            push_target(
                &mut targets,
                npm_cache,
                TargetKind::CacheDir,
                min_age_days,
            );
        }

        // ── Yarn cache ────────────────────────────────────────────────────────
        let yarn_cache = home.join(".yarn").join("cache");
        if yarn_cache.exists() {
            push_target(
                &mut targets,
                yarn_cache,
                TargetKind::CacheDir,
                min_age_days,
            );
        }
    }

    // ── Docker builder cache ──────────────────────────────────────────────────
    // Docker stores its build cache in a well-known path on Linux
    let docker_overlay = PathBuf::from("/var/lib/docker/overlay2");
    if docker_overlay.exists() {
        push_target(
            &mut targets,
            docker_overlay,
            TargetKind::DockerCache,
            min_age_days,
        );
    }

    // macOS Docker Desktop location
    if let Some(home) = dirs::home_dir() {
        let docker_desktop = home
            .join("Library")
            .join("Containers")
            .join("com.docker.docker")
            .join("Data")
            .join("vms")
            .join("0")
            .join("data");
        if docker_desktop.exists() {
            push_target(
                &mut targets,
                docker_desktop,
                TargetKind::DockerCache,
                min_age_days,
            );
        }
    }

    Ok(targets)
}

fn push_target(
    targets: &mut Vec<CleanTarget>,
    path: PathBuf,
    kind: TargetKind,
    min_age_days: u64,
) {
    let size_bytes = dir_size(&path);
    if size_bytes == 0 {
        return;
    }
    let age_days = folder_age_days(&path);
    let is_stale = age_days >= min_age_days;
    let project_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "system".to_string());

    targets.push(CleanTarget {
        path,
        kind,
        size_bytes,
        age_days,
        is_stale,
        project_name,
    });
}
