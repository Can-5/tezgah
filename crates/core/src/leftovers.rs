use std::collections::HashMap;
use std::fs::{self, File, TryLockError};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::model::LeftoverKind::{self, Build, Cache, Packages};
use crate::{find, git};

/// Nothing below these is a leftover: packed applications bring their own `node_modules`, and system images,
/// installed libraries and virtual environments their own `__pycache__`.
const FINISHED: &[&str] = &["dist", "out", "bin", "usr", "site-packages", "squashfs-root"];

/// Says whether a folder can be made again. The name alone is never enough: something beside or in it must prove it.
/// `dist`, `out` and `bin` are left out, because people keep finished releases there.
pub fn classify(dir: &Path) -> Option<LeftoverKind> {
    let name = dir.file_name()?.to_str()?;
    if dir.parent()?.iter().any(|part| FINISHED.iter().any(|f| part == *f)) {
        return None;
    }
    let beside = |files: &[&str]| dir.parent().is_some_and(|p| files.iter().any(|f| p.join(f).is_file()));
    match name {
        "target" if beside(&["Cargo.toml", "pom.xml"]) || dir.join("CACHEDIR.TAG").is_file() => Some(Build),
        "node_modules" if beside(&["package.json"]) => Some(Packages),
        ".venv" | "venv"
            if dir.join("pyvenv.cfg").is_file() && beside(&["pyproject.toml", "requirements.txt", "uv.lock", "Pipfile", "setup.py"]) =>
        {
            Some(Packages)
        }
        "build" | ".gradle" if beside(&["build.gradle", "build.gradle.kts"]) => Some(Build),
        ".next" | ".svelte-kit" | ".turbo" | ".parcel-cache" | ".nuxt" if beside(&["package.json"]) => Some(Cache),
        ".godot" if beside(&["project.godot"]) => Some(Cache),
        ".dart_tool" if beside(&["pubspec.yaml"]) => Some(Cache),
        "__pycache__" | ".pytest_cache" | ".mypy_cache" | ".ruff_cache" => Some(Cache),
        _ => None,
    }
}

/// Whether files here are stored compressed. Their real size is not known without root rights.
pub fn compressed(dir: &Path) -> bool {
    let table = fs::read_to_string("/proc/self/mounts").unwrap_or_default();
    is_compressed(&table, dir)
}

fn is_compressed(table: &str, dir: &Path) -> bool {
    let mounts = table.lines().filter_map(|l| {
        let mut parts = l.split(' ').skip(1);
        // Spaces are written as \040.
        Some((parts.next()?.replace("\\040", " "), parts.nth(1)?))
    });
    let nearest = mounts.filter(|(at, _)| dir.starts_with(at)).max_by_key(|(at, _)| at.len());
    nearest.is_some_and(|(_, options)| options.split(',').any(|o| o.starts_with("compress")))
}

/// Space that comes free if the folder goes, before compression, and the number of folders that could not be read.
/// A file with several names counts once, and not at all when one of its names lies elsewhere, as pnpm's store does.
pub fn size(dir: &Path) -> (u64, u64) {
    let (mut bytes, mut unreadable) = (0, 0);
    let mut linked: HashMap<(u64, u64), (u64, u64)> = HashMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = fs::read_dir(&d) else {
            unreadable += 1;
            continue;
        };
        for e in entries.flatten() {
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                stack.push(e.path());
            } else if m.nlink() > 1 {
                linked.entry((m.dev(), m.ino())).or_insert((m.nlink(), m.blocks() * 512)).0 -= 1;
            } else {
                bytes += m.blocks() * 512;
            }
        }
    }
    (
        bytes + linked.values().filter(|(left, _)| *left == 0).map(|(_, b)| b).sum::<u64>(),
        unreadable,
    )
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "code", content = "detail", rename_all = "snake_case")]
pub enum RemoveError {
    /// Not below a folder the user chose, reached through a link, or gone.
    NotAllowed,
    /// Nothing proves any more that it can be made again.
    NotLeftover,
    /// Git tracks files in it.
    Tracked,
    /// Named program is using it.
    InUse(String),
    /// Part of it may be gone.
    Failed(String),
}

/// Deletes one leftover for good and returns the freed bytes. Checks everything anew, since the scan may be old.
pub fn remove(path: &Path, roots: &[PathBuf]) -> Result<u64, RemoveError> {
    let real = path.canonicalize().map_err(|_| RemoveError::NotAllowed)?;
    let below = |r: &PathBuf| r.canonicalize().is_ok_and(|r| real != r && real.starts_with(r));
    if real != path || !real.is_dir() || !roots.iter().any(below) {
        return Err(RemoveError::NotAllowed);
    }
    let parent = real.parent().ok_or(RemoveError::NotAllowed)?;
    if classify(&real).is_none() || find::is_repo(&real) {
        return Err(RemoveError::NotLeftover);
    }
    // Something mounted here is not ours to empty.
    let device = |p: &Path| fs::metadata(p).map(|m| m.dev()).ok();
    if device(&real) != device(parent) {
        return Err(RemoveError::NotAllowed);
    }
    match git::tracked(parent, &[&real]) {
        Ok(t) if !t.is_empty() => return Err(RemoveError::Tracked),
        Err(e) if parent.ancestors().any(find::is_repo) => return Err(RemoveError::Failed(e)),
        _ => {}
    }
    if let Some(program) = user(&real, parent) {
        return Err(RemoveError::InUse(program));
    }
    let (bytes, _) = size(&real);
    fs::remove_dir_all(&real).map_err(|e| RemoveError::Failed(e.to_string()))?;
    Ok(bytes)
}

/// A program that would break: a running build, one started from this folder, or a server on these packages.
fn user(dir: &Path, parent: &Path) -> Option<String> {
    if cargo_is_building(dir) {
        return Some("cargo".into());
    }
    let packages = dir.ends_with("node_modules");
    for p in fs::read_dir("/proc").ok()?.flatten() {
        let link = |name: &str| fs::read_link(p.path().join(name)).unwrap_or_default();
        let (exe, cwd) = (link("exe"), link("cwd"));
        let name = exe.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let server = packages && cwd.starts_with(parent) && matches!(name.as_str(), "node" | "bun" | "deno");
        if exe.starts_with(dir) || cwd.starts_with(dir) || server {
            return Some(name);
        }
    }
    None
}

/// Cargo holds a lock on a file in each profile folder: target/debug, target/<triple>/release.
fn cargo_is_building(target: &Path) -> bool {
    let folders = |d: &Path| {
        fs::read_dir(d)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect::<Vec<_>>()
    };
    let first = folders(target);
    let second: Vec<PathBuf> = first
        .iter()
        .filter(|d| !d.join(".cargo-lock").exists())
        .flat_map(|d| folders(d))
        .collect();
    first.iter().chain(&second).any(|d| {
        let locked = |f: File| matches!(f.try_lock(), Err(TryLockError::WouldBlock));
        [".cargo-lock", ".cargo-build-lock", ".cargo-artifact-lock"]
            .iter()
            .any(|n| File::open(d.join(n)).is_ok_and(locked))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compression_is_read_from_the_nearest_mount() {
        let table = "/dev/a / ext4 rw 0 0\n/dev/b /home btrfs rw,compress=zstd:1,ssd 0 0\n/dev/c /home/a\\040b xfs rw 0 0\n";
        let at = |p: &str| is_compressed(table, Path::new(p));
        assert!(at("/home/x"));
        assert!(!at("/home/a b/x") && !at("/srv") && !at("/homely"));
    }
}
