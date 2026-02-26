# 🧹 cleaner-rs

A high-performance CLI tool written in Rust to reclaim disk space by identifying and cleaning build artifacts and dependency folders across your development projects.

## Features

- **Safe workflow** — Scan → Report → Interactive Confirm → Clean. Nothing is deleted without your explicit confirmation.
- **Recursive scanning** with `walkdir` across one or many root directories
- **Smart detection** of 15+ artifact types: `target/`, `node_modules/`, `build/`, `dist/`, `__pycache__`, Python venvs, Gradle, Maven caches, and more
- **False-positive prevention** — validates each candidate against its sibling project files (e.g. `Cargo.toml`, `package.json`)
- **Staleness analysis** — calculates `mtime` of contents and flags projects inactive for more than N days (default: 14)
- **Interactive TUI** — `dialoguer` multi-select checkboxes with stale targets pre-selected
- **Progress bars** via `indicatif` during deletion
- **Dry-run mode** — `--dry-run` shows exactly what would be deleted and how much space would be freed
- **System cache detection** — `--system` flag scans Cargo registry, npm/Yarn caches, Maven, Gradle, Xcode DerivedData, and Docker build cache
- **JSON output** — `--json` for scripting and CI pipelines
- **Auto-confirm** — `--yes` for non-interactive use

## Installation

```bash
# Clone and build
git clone https://github.com/you/cleaner-rs
cd cleaner-rs
cargo build --release

# Install to your PATH
cargo install --path .
```

## Usage

```bash
# Scan the current directory (interactive)
cleaner-rs

# Scan specific directories
cleaner-rs ~/Projects ~/Work ~/Documents

# Dry run — see what would be deleted without touching anything
cleaner-rs ~/Projects --dry-run

# Also detect system-level caches (Cargo registry, Docker, Xcode, npm, Yarn, Maven, Gradle)
cleaner-rs ~/Projects --system

# Change the staleness threshold (default: 14 days)
cleaner-rs ~/Projects --min-age 30

# Non-interactive: auto-confirm all selections
cleaner-rs ~/Projects --yes

# Output results as JSON (useful for scripting)
cleaner-rs ~/Projects --json

# Combine flags
cleaner-rs ~/Projects ~/Work --dry-run --system --min-age 7
```

## Detected Artifact Types

| Icon | Type | Folder Names | Validation |
|------|------|--------------|------------|
| 🦀 | Cargo target | `target/` | Requires sibling `Cargo.toml` |
| 📦 | node_modules | `node_modules/` | Requires sibling `package.json` |
| 🔨 | Build dir | `build/`, `dist/`, `out/` | Requires a project file sibling |
| 💾 | Cache dir | `.cache/`, `.next/`, `.nuxt/`, `.parcel-cache/`, `.turbo/` | — |
| 🐍 | Python venv | `venv/`, `.venv/`, `env/` | Checks for `pyvenv.cfg` or `bin/activate` |
| 🐍 | Python cache | `__pycache__/` | — |
| 🐘 | Gradle cache | `.gradle/` | — |
| 🍎 | Swift build | `.build/` | Requires sibling `Package.swift` |
| 🦀 | Cargo registry | `~/.cargo/registry`, `~/.cargo/git` | `--system` only |
| 🐳 | Docker cache | `/var/lib/docker/overlay2` | `--system` only |
| 🍎 | Xcode DerivedData | `~/Library/Developer/Xcode/DerivedData` | `--system` only |
| ☕ | Maven cache | `~/.m2/repository` | `--system` only |
| 🐘 | Gradle user cache | `~/.gradle/caches` | `--system` only |
| 💾 | npm cache | `~/.npm/_cacache` | `--system` only |
| 💾 | Yarn cache | `~/.yarn/cache` | `--system` only |

## Example Output

```
  ╔═══════════════════════════════════════════╗
  ║   🧹  cleaner-rs  —  disk space reclaimer ║
  ╚═══════════════════════════════════════════╝

  ⠙  Scan complete — 12 candidate(s) found

  Found 12 candidate(s) — 4.32 GiB total  (8 stale)

  #    STALE  TYPE                SIZE        AGE  PATH
  ──────────────────────────────────────────────────────────────────────────────────────────
  1      ●   🦀 Cargo target      1.82 GiB    92 days  /home/user/Work/api-service/target
  2      ●   📦 node_modules      842.3 MiB   61 days  /home/user/Work/old-frontend/node_modules
  3          🦀 Cargo target      220.1 MiB    3 days  /home/user/Projects/cleaner-rs/target
  ...

  → Select targets to clean (SPACE = toggle, ENTER = confirm, 'a' = all)

  ❯ ◉  🦀 Cargo target      1.82 GiB    92 days  .../api-service/target
    ◉  📦 node_modules      842.3 MiB   61 days  .../old-frontend/node_modules
    ○  🦀 Cargo target      220.1 MiB    3 days  .../cleaner-rs/target

  Selected 2 target(s) — 2.64 GiB will be freed

  • removed  /home/user/Work/api-service/target          (1.82 GiB)
  • removed  /home/user/Work/old-frontend/node_modules   (842.3 MiB)

  ✔  Done! Freed 2.64 GiB.
```

## Tech Stack

| Crate | Purpose |
|-------|---------|
| `clap v4` | CLI argument parsing with derive macros |
| `walkdir` | Efficient recursive directory traversal |
| `dialoguer` | Interactive multi-select TUI |
| `indicatif` | Spinner and progress bars |
| `fs_extra` | Recursive directory deletion |
| `colored` | Terminal color output |
| `humansize` | Human-readable file sizes |
| `chrono` | Date/time utilities |
| `serde` / `serde_json` | JSON serialization |
| `dirs` | Cross-platform home/config paths |
| `anyhow` | Ergonomic error handling |

## Safety

- `cleaner-rs` **never deletes anything** without going through the interactive multi-select step (unless `--yes` is explicitly passed).
- Each detected artifact is validated against sibling project files to reduce false positives.
- `--dry-run` can always be used to preview the full deletion list risk-free.
- The tool does not follow symlinks during scanning.

## Contributing

PRs welcome! Some ideas for future improvements:

- [ ] Config file (`~/.config/cleaner-rs/config.toml`) to persist scan paths and exclusions
- [ ] `--exclude` glob patterns
- [ ] Git-aware mode: only clean branches that are merged or stale
- [ ] Undo log to restore accidentally deleted folders
- [ ] TUI dashboard (ratatui)
- [ ] Watch mode with automatic periodic clean suggestions

## License

MIT
