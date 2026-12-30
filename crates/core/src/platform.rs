//! What differs between Linux, macOS and Windows: file facts, running programs, compressed disks.

use std::fs::Metadata;
use std::path::{Path, PathBuf};

/// A file on its disk, for files that have several names.
pub type Id = (u64, u64);

/// A path without links. Windows would add `\\?\` in front, which git and people do not write.
pub fn real(path: &Path) -> std::io::Result<PathBuf> {
    dunce::canonicalize(path)
}

/// Unix seconds of the last change.
pub fn changed(m: &Metadata) -> i64 {
    let since = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
    since.map_or(0, |d| d.as_secs() as i64)
}

#[cfg(unix)]
mod files {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    /// Space on the disk.
    pub fn space(m: &Metadata) -> u64 {
        m.blocks() * 512
    }

    /// Which file this is and how many names it has, if it has more than one.
    pub fn shared(_: &Path, m: &Metadata) -> Option<(Id, u64)> {
        (m.nlink() > 1).then(|| ((m.dev(), m.ino()), m.nlink()))
    }

    pub fn disk(path: &Path) -> Option<u64> {
        std::fs::metadata(path).map(|m| m.dev()).ok()
    }
}

#[cfg(windows)]
mod files {
    use super::*;
    use winapi_util::{Handle, file};

    pub fn space(m: &Metadata) -> u64 {
        m.len()
    }

    pub fn shared(path: &Path, _: &Metadata) -> Option<(Id, u64)> {
        // Asking opens the file, so only folders where links are common pay for it.
        if !path.iter().any(|part| part == "node_modules" || part == "target") {
            return None;
        }
        let info = file::information(Handle::from_path(path).ok()?).ok()?;
        let links = info.number_of_links();
        (links > 1).then(|| ((info.volume_serial_number(), info.file_index()), links))
    }

    pub fn disk(path: &Path) -> Option<u64> {
        Some(file::information(Handle::from_path_any(path).ok()?).ok()?.volume_serial_number())
    }
}

pub use files::{disk, shared, space};

/// A running program: its name, file and working folder. What the system keeps to itself is empty.
pub struct Program {
    pub name: String,
    pub file: PathBuf,
    pub folder: PathBuf,
}

#[cfg(target_os = "linux")]
pub fn programs() -> Result<Vec<Program>, String> {
    let list = std::fs::read_dir("/proc").map_err(|e| e.to_string())?.flatten();
    let link = |p: &Path, name: &str| std::fs::read_link(p.join(name)).unwrap_or_default();
    let found = list.map(|p| p.path()).map(|p| (link(&p, "exe"), link(&p, "cwd")));
    let program = |(file, folder): (PathBuf, PathBuf)| Program {
        name: file.file_name().unwrap_or_default().to_string_lossy().into_owned(),
        file,
        folder,
    };
    Ok(found.map(program).collect())
}

#[cfg(not(target_os = "linux"))]
pub fn programs() -> Result<Vec<Program>, String> {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
    let mut system = System::new().map_err(|e| e.to_string())?;
    let what = ProcessRefreshKind::nothing()
        .with_exe(UpdateKind::Always)
        .with_cwd(UpdateKind::Always);
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, what);
    let path = |p: Option<&Path>| p.map(|p| dunce::simplified(p).to_path_buf()).unwrap_or_default();
    let program = |p: &sysinfo::Process| Program {
        name: p.name().to_string_lossy().trim_end_matches(".exe").to_owned(),
        file: path(p.exe()),
        folder: path(p.cwd()),
    };
    Ok(system.processes().values().map(program).collect())
}

/// Whether files here are stored compressed. Their real size is not known without root rights.
#[cfg(target_os = "linux")]
pub fn compressed(dir: &Path) -> bool {
    let table = std::fs::read_to_string("/proc/self/mounts").unwrap_or_default();
    is_compressed(&table, dir)
}

/// macOS counts compressed blocks itself, and Windows compresses single folders only when asked.
#[cfg(not(target_os = "linux"))]
pub fn compressed(_: &Path) -> bool {
    false
}

#[cfg(target_os = "linux")]
fn is_compressed(table: &str, dir: &Path) -> bool {
    let mounts = table.lines().filter_map(|l| {
        let mut parts = l.split(' ').skip(1);
        // Spaces are written as \040.
        Some((parts.next()?.replace("\\040", " "), parts.nth(1)?))
    });
    let nearest = mounts.filter(|(at, _)| dir.starts_with(at)).max_by_key(|(at, _)| at.len());
    nearest.is_some_and(|(_, options)| options.split(',').any(|o| o.starts_with("compress")))
}

#[cfg(all(test, target_os = "linux"))]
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
