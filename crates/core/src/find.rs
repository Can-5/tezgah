use std::fs;
use std::path::{Path, PathBuf};

use crate::leftovers;

const MAX_DEPTH: usize = 4;

/// Files that make a folder a project.
const MARKERS: &[&str] = &[
    "Cargo.toml",
    "package.json",
    "pyproject.toml",
    "setup.py",
    "requirements.txt",
    "go.mod",
    "CMakeLists.txt",
    "Makefile",
    "meson.build",
    "project.godot",
    "pom.xml",
    "build.gradle",
    "build.gradle.kts",
    "composer.json",
    "Gemfile",
    "pubspec.yaml",
    "mix.exs",
    "Package.swift",
    "deno.json",
    "docker-compose.yml",
    "Dockerfile",
    "README.md",
    "index.html",
    "main.py",
    "app.py",
];

/// All projects below the roots, sorted, without repeats.
pub fn projects(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for root in roots {
        container(root, 0, &mut out);
    }
    out.sort();
    out.dedup();
    out
}

/// A folder that holds projects. It is one itself only when it has a repository.
fn container(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if is_repo(dir) {
        out.push(dir.to_path_buf());
    }
    if depth >= MAX_DEPTH {
        return;
    }
    for child in children(dir) {
        let project = is_repo(&child) || has_marker(&child);
        if !project || holds_repos(&child) {
            container(&child, depth + 1, out);
        } else {
            out.push(child);
        }
    }
}

pub fn is_repo(dir: &Path) -> bool {
    dir.join(".git").exists()
}

fn has_marker(dir: &Path) -> bool {
    MARKERS.iter().any(|m| dir.join(m).is_file())
        || fs::read_dir(dir).is_ok_and(|d| {
            d.flatten().any(|e| {
                Path::new(&e.file_name())
                    .extension()
                    .is_some_and(|x| x == "sln" || x == "csproj" || x == "xcodeproj")
            })
        })
}

/// Several real repositories side by side. A submodule has a file as `.git` and does not count.
fn holds_repos(dir: &Path) -> bool {
    children(dir).iter().filter(|c| c.join(".git").is_dir()).nth(1).is_some()
}

fn children(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    // file_type does not follow links, so a link never leads out of the root.
    let folders = entries.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir()));
    let visible = folders.filter(|e| !e.file_name().as_encoded_bytes().starts_with(b"."));
    visible.map(|e| e.path()).filter(|p| leftovers::classify(p).is_none()).collect()
}
