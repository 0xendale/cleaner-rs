use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// The kind of artifact/cache a target represents.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TargetKind {
    /// Rust build output (`target/`)
    CargoTarget,
    /// Node.js dependencies (`node_modules/`)
    NodeModules,
    /// Generic build output (`build/`, `dist/`, `out/`)
    BuildDir,
    /// Generic cache directory (`.cache/`, `.next/`, `.nuxt/`, etc.)
    CacheDir,
    /// Python virtual environment (`venv/`, `.venv/`, `env/`)
    PythonVenv,
    /// Python bytecode cache (`__pycache__/`)
    PythonCache,
    /// Gradle caches (`.gradle/`)
    GradleCache,
    /// Maven local repo (`.m2/`)
    MavenCache,
    /// Cargo registry (`~/.cargo/registry`)
    CargoRegistry,
    /// Docker builder cache
    DockerCache,
    /// Xcode DerivedData
    XcodeDerivedData,
    /// Swift Package Manager build artifacts (`.build/`)
    SwiftBuild,
    /// Generic / unknown
    Other,
}

impl TargetKind {
    /// Human-readable label for display
    pub fn label(&self) -> &'static str {
        match self {
            TargetKind::CargoTarget => "Cargo target",
            TargetKind::NodeModules => "node_modules",
            TargetKind::BuildDir => "Build dir",
            TargetKind::CacheDir => "Cache dir",
            TargetKind::PythonVenv => "Python venv",
            TargetKind::PythonCache => "Python __pycache__",
            TargetKind::GradleCache => "Gradle cache",
            TargetKind::MavenCache => "Maven cache",
            TargetKind::CargoRegistry => "Cargo registry",
            TargetKind::DockerCache => "Docker cache",
            TargetKind::XcodeDerivedData => "Xcode DerivedData",
            TargetKind::SwiftBuild => "Swift build",
            TargetKind::Other => "Other",
        }
    }

    /// Emoji for display
    pub fn icon(&self) -> &'static str {
        match self {
            TargetKind::CargoTarget => "🦀",
            TargetKind::NodeModules => "📦",
            TargetKind::BuildDir => "🔨",
            TargetKind::CacheDir => "💾",
            TargetKind::PythonVenv => "🐍",
            TargetKind::PythonCache => "🐍",
            TargetKind::GradleCache => "🐘",
            TargetKind::MavenCache => "☕",
            TargetKind::CargoRegistry => "🦀",
            TargetKind::DockerCache => "🐳",
            TargetKind::XcodeDerivedData => "🍎",
            TargetKind::SwiftBuild => "🍎",
            TargetKind::Other => "🗑",
        }
    }
}

/// A single folder candidate for cleaning.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanTarget {
    /// Absolute path to the folder
    pub path: PathBuf,
    /// What kind of artifact this is
    pub kind: TargetKind,
    /// Total size in bytes (recursive)
    pub size_bytes: u64,
    /// Days since last modification
    pub age_days: u64,
    /// Whether this project is considered "cold" (age > threshold)
    pub is_stale: bool,
    /// Parent project name (directory containing the artifact)
    pub project_name: String,
}

impl CleanTarget {
    /// Display string used in the multi-select list
    pub fn display_label(&self) -> String {
        format!(
            "{icon}  {kind:<18}  {size:<10}  {age:>4} days  {path}",
            icon = self.kind.icon(),
            kind = self.kind.label(),
            size = humansize::format_size(self.size_bytes, humansize::BINARY),
            age = self.age_days,
            path = self.path.display(),
        )
    }
}
