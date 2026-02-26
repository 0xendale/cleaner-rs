use anyhow::Result;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use walkdir::WalkDir;

use crate::types::{CleanTarget, TargetKind};

/// Folder names that are candidates for cleaning, paired with their kind.
const ARTIFACT_DIRS: &[(&str, TargetKind)] = &[
    ("target",        TargetKind::CargoTarget),
    ("node_modules",  TargetKind::NodeModules),
    ("build",         TargetKind::BuildDir),
    ("dist",          TargetKind::BuildDir),
    ("out",           TargetKind::BuildDir),
    (".cache",        TargetKind::CacheDir),
    (".next",         TargetKind::CacheDir),
    (".nuxt",         TargetKind::CacheDir),
    (".parcel-cache", TargetKind::CacheDir),
    (".turbo",        TargetKind::CacheDir),
    ("venv",          TargetKind::PythonVenv),
    (".venv",         TargetKind::PythonVenv),
    ("env",           TargetKind::PythonVenv),
    ("__pycache__",   TargetKind::PythonCache),
    (".gradle",       TargetKind::GradleCache),
    (".build",        TargetKind::SwiftBuild),
];

/// Scan the given directories and return all matching clean targets.
pub fn scan(dirs: &[PathBuf], min_age_days: u64, max_depth: usize) -> Result<Vec<CleanTarget>> {
    let mut targets: Vec<CleanTarget> = Vec::new();
    // Track visited canonical paths to avoid duplicates
    let mut seen: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();

    for root in dirs {
        let root = root.canonicalize().unwrap_or_else(|_| root.clone());
        scan_dir(&root, min_age_days, max_depth, &mut targets, &mut seen)?;
    }

    // Sort: stale first, then by size descending
    targets.sort_by(|a, b| {
        b.is_stale
            .cmp(&a.is_stale)
            .then(b.size_bytes.cmp(&a.size_bytes))
    });

    Ok(targets)
}

fn scan_dir(
    root: &Path,
    min_age_days: u64,
    max_depth: usize,
    targets: &mut Vec<CleanTarget>,
    seen: &mut std::collections::HashSet<PathBuf>,
) -> Result<()> {
    let mut walker = WalkDir::new(root)
        .max_depth(max_depth)
        .follow_links(false)
        .into_iter();

    loop {
        let entry = match walker.next() {
            None => break,
            Some(Err(_)) => continue,
            Some(Ok(e)) => e,
        };

        if !entry.file_type().is_dir() {
            continue;
        }

        let name = entry.file_name().to_string_lossy();

        // Skip .app bundles — installed applications, not build artifacts
        if name.ends_with(".app") {
            walker.skip_current_dir();
            continue;
        }

        // Skip Go module cache (pkg/mod) — managed by Go toolchain, not safe to clean
        if name == "mod" {
            if let Some(parent) = entry.path().parent() {
                if parent.file_name().map(|n| n == "pkg").unwrap_or(false) {
                    walker.skip_current_dir();
                    continue;
                }
            }
        }

        // Skip hidden dirs that are not our targets (e.g. .git), without descending
        if entry.depth() > 0 && name.starts_with('.') && !is_target_name(&name) {
            walker.skip_current_dir();
            continue;
        }

        if let Some(kind) = classify_dir(&name) {
            let path = entry.path().to_path_buf();
            let canonical = path.canonicalize().unwrap_or_else(|_| path.clone());

            // Never descend into an artifact dir regardless of whether we keep it
            walker.skip_current_dir();

            if seen.contains(&canonical) {
                continue;
            }
            seen.insert(canonical);

            if !validate_target(&path, &kind) {
                continue;
            }

            let size_bytes = dir_size(&path);
            let age_days = folder_age_days(&path);
            let is_stale = age_days >= min_age_days;
            let project_name = path
                .parent()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "unknown".to_string());

            targets.push(CleanTarget {
                path,
                kind,
                size_bytes,
                age_days,
                is_stale,
                project_name,
            });
        }
    }

    Ok(())
}

fn is_target_name(name: &str) -> bool {
    ARTIFACT_DIRS.iter().any(|(n, _)| *n == name)
}

fn classify_dir(name: &str) -> Option<TargetKind> {
    ARTIFACT_DIRS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, k)| k.clone())
}

/// Extra heuristics to reduce false positives.
fn validate_target(path: &Path, kind: &TargetKind) -> bool {
    match kind {
        TargetKind::CargoTarget => {
            // Must have a Cargo.toml sibling
            path.parent()
                .map(|p| p.join("Cargo.toml").exists())
                .unwrap_or(false)
        }
        TargetKind::NodeModules => {
            // Must have a package.json sibling
            path.parent()
                .map(|p| p.join("package.json").exists())
                .unwrap_or(false)
        }
        TargetKind::PythonVenv => {
            // Should contain a pyvenv.cfg or bin/activate
            path.join("pyvenv.cfg").exists() || path.join("bin").join("activate").exists()
        }
        TargetKind::SwiftBuild => {
            // Must have a Package.swift sibling
            path.parent()
                .map(|p| p.join("Package.swift").exists())
                .unwrap_or(false)
        }
        TargetKind::BuildDir => {
            // Avoid flagging common non-artifact "build" dirs (e.g. inside node_modules)
            // Only accept if parent has a recognisable project file
            let parent = path.parent();
            parent
                .map(|p| {
                    p.join("Makefile").exists()
                        || p.join("CMakeLists.txt").exists()
                        || p.join("package.json").exists()
                        || p.join("Cargo.toml").exists()
                        || p.join("pyproject.toml").exists()
                        || p.join("setup.py").exists()
                        || p.join("build.gradle").exists()
                        || p.join("pom.xml").exists()
                })
                .unwrap_or(false)
        }
        _ => true,
    }
}

/// Recursively calculate directory size in bytes.
pub fn dir_size(path: &Path) -> u64 {
    WalkDir::new(path)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

/// Return age of the directory in days based on mtime of its contents.
/// We use the most recently modified file inside as the "last active" time.
pub fn folder_age_days(path: &Path) -> u64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let newest_mtime: u64 = WalkDir::new(path)
        .max_depth(3) // shallow scan for speed
        .into_iter()
        .flatten()
        .filter_map(|e| e.metadata().ok())
        .filter_map(|m| m.modified().ok())
        .filter_map(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .max()
        .unwrap_or(0);

    if now > newest_mtime {
        (now - newest_mtime) / 86_400
    } else {
        0
    }
}
