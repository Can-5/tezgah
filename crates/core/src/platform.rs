//! What differs between Linux, macOS and Windows: file facts, running programs, compressed disks.

use std::fs::Metadata;
use std::path::{Path, PathBuf};

/// A file on its disk, for files that have several names.
pub type Id = (u64, u64);

/// A path without links. Windows would add `\\?\` in front, which git and people do not write.
pub fn real(path: &Path) -> std::io::Result<PathBuf> {
    dunce::canonicalize(path)
}

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(i64::MAX, |d| d.as_secs() as i64)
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

/// Free bytes on the disks of these folders together, after waiting until deleted files have really gone.
#[cfg(unix)]
pub fn free(folders: &[PathBuf]) -> Option<u64> {
    let mut disks = std::collections::HashMap::new();
    for f in folders {
        settle(f);
        let s = rustix::fs::statvfs(f).ok()?;
        // Parts of one Btrfs disk have numbers of their own, but the same total size. Two disks of exactly the same size
        // count as one: better to say too little than to count the free space of a disk twice.
        disks.entry(s.f_blocks * s.f_frsize).or_insert(s.f_bavail * s.f_frsize);
    }
    Some(disks.values().sum())
}

/// Other systems say it only through unsafe calls.
#[cfg(not(unix))]
pub fn free(_: &[PathBuf]) -> Option<u64> {
    None
}

/// Waits until deleted space is really free. Btrfs gives it back only when it writes its books.
#[cfg(unix)]
fn settle(dir: &Path) {
    #[cfg(target_os = "linux")]
    if let Ok(d) = std::fs::File::open(dir) {
        let _ = rustix::fs::syncfs(d);
    }
    #[cfg(not(target_os = "linux"))]
    let _ = dir;
}

/// When a file or its name, rights or place last changed. Copies keep the old date of the content, but not this one.
pub fn touched(m: &Metadata) -> i64 {
    #[cfg(unix)]
    let inner = std::os::unix::fs::MetadataExt::ctime(m);
    #[cfg(not(unix))]
    let inner = m
        .created()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs() as i64);
    inner.max(changed(m))
}

/// Whether two folders lie on different disks, so that one survives the other. Two partitions of a disk do not count,
/// and neither does memory.
#[cfg(target_os = "linux")]
pub fn apart(a: &Path, b: &Path) -> bool {
    let table = std::fs::read_to_string("/proc/self/mounts").unwrap_or_default();
    match (source(&table, a), source(&table, b)) {
        (Some(a), Some(b)) => a.is_disjoint(&b) && !b.contains("memory"),
        // Unsure means it does not count as a copy.
        _ => false,
    }
}

#[cfg(not(target_os = "linux"))]
pub fn apart(a: &Path, b: &Path) -> bool {
    matches!((disk(a), disk(b)), (Some(a), Some(b)) if a != b)
}

/// Pools such as mergerfs also write their source with a colon, so only these count as another computer.
#[cfg(target_os = "linux")]
const NETWORK: &[&str] = &[
    "nfs",
    "nfs4",
    "cifs",
    "smb3",
    "ceph",
    "9p",
    "davfs",
    "fuse.sshfs",
    "fuse.rclone",
    "fuse.gvfsd-fuse",
    "fuse.kio-fuse",
    "fuse.curlftpfs",
    "fuse.davfs2",
    "fuse.glusterfs",
    "fuse.s3fs",
];

/// The disks behind a folder, or the address of a network folder.
#[cfg(target_os = "linux")]
fn source(table: &str, dir: &Path) -> Option<std::collections::BTreeSet<String>> {
    let mounts = table.lines().filter_map(|l| {
        let mut parts = l.split(' ');
        let (from, at, kind) = (parts.next()?, parts.next()?.replace("\\040", " "), parts.next()?);
        dir.starts_with(&at).then_some((at, from, kind))
    });
    // The last of several mounts on one place is the visible one, and max_by_key returns the last.
    let (at, from, kind) = mounts.max_by_key(|(at, ..)| at.len())?;
    // The sandbox portal shows folders of any disk and does not say which.
    if from == "portal" {
        return None;
    }
    if NETWORK.contains(&kind) {
        return Some([from.to_owned()].into());
    }
    if matches!(kind, "tmpfs" | "ramfs" | "overlay") {
        return Some(["memory".to_owned()].into());
    }
    // What cannot be placed does not count.
    let device = std::fs::canonicalize(from).ok()?;
    // An encrypted folder or a disk image is as safe as the disk it lies on.
    if !device.starts_with("/dev") {
        return if device.starts_with(Path::new(&at)) {
            None
        } else {
            source(table, &device)
        };
    }
    let mut out = std::collections::BTreeSet::new();
    whole_disks(&device.file_name()?.to_string_lossy(), &mut out);
    Some(out)
}

/// Follows encryption and RAID down to real disks, and partitions up to theirs.
#[cfg(target_os = "linux")]
fn whole_disks(name: &str, out: &mut std::collections::BTreeSet<String>) {
    let at = Path::new("/sys/class/block").join(name);
    if let Ok(image) = std::fs::read_to_string(at.join("loop/backing_file")) {
        let table = std::fs::read_to_string("/proc/self/mounts").unwrap_or_default();
        // An image that cannot be placed must not look like a disk of its own.
        out.extend(source(&table, Path::new(image.trim_end())).unwrap_or_else(|| ["memory".to_owned()].into()));
        return;
    }
    let below: Vec<_> = std::fs::read_dir(at.join("slaves")).into_iter().flatten().flatten().collect();
    if !below.is_empty() {
        for b in below {
            whole_disks(&b.file_name().to_string_lossy(), out);
        }
    } else if let (true, Ok(real)) = (at.join("partition").exists(), std::fs::canonicalize(&at)) {
        out.extend(real.parent().and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned()));
    } else {
        out.insert(name.to_owned());
    }
}

/// A running program: its name, file and working folder. What the system keeps to itself is empty.
pub struct Program {
    pub name: String,
    pub file: PathBuf,
    pub folder: PathBuf,
    /// The first words of its command line.
    pub words: Vec<String>,
}

impl Program {
    /// Also finds tools that run inside another program: `node /usr/bin/npm`, `python3 -m pip`.
    pub fn is(&self, tool: &str) -> bool {
        let same = |word: &str| {
            let name = Path::new(word).file_name().unwrap_or_default().to_string_lossy();
            let name = name.split(['.', ' ']).next().unwrap_or_default();
            name.trim_end_matches("-cli") == tool
        };
        self.name == tool || self.words.iter().any(|w| same(w))
    }

    /// Fedora calls it node-22.
    pub fn runs_scripts(&self) -> bool {
        matches!(self.name.as_str(), "node" | "bun" | "deno") || self.name.starts_with("node-")
    }
}

const WORDS: usize = 4;

#[cfg(target_os = "linux")]
pub fn programs() -> Result<Vec<Program>, String> {
    let list = std::fs::read_dir("/proc").map_err(|e| e.to_string())?.flatten();
    let link = |p: &Path, name: &str| std::fs::read_link(p.join(name)).unwrap_or_default();
    let found = list.map(|p| p.path()).map(|p| {
        let line = std::fs::read(p.join("cmdline")).unwrap_or_default();
        let words = line.split(|b| *b == 0).filter(|w| !w.is_empty()).take(WORDS);
        let words = words.map(|w| String::from_utf8_lossy(w).into_owned()).collect();
        (link(&p, "exe"), link(&p, "cwd"), words)
    });
    let program = |(file, folder, words): (PathBuf, PathBuf, Vec<String>)| Program {
        name: file.file_name().unwrap_or_default().to_string_lossy().into_owned(),
        file,
        folder,
        words,
    };
    Ok(found.map(program).collect())
}

#[cfg(not(target_os = "linux"))]
pub fn programs() -> Result<Vec<Program>, String> {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
    let mut system = System::new().map_err(|e| e.to_string())?;
    let what = ProcessRefreshKind::nothing()
        .with_exe(UpdateKind::Always)
        .with_cwd(UpdateKind::Always)
        .with_cmd(UpdateKind::Always);
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, what);
    let path = |p: Option<&Path>| p.map(|p| dunce::simplified(p).to_path_buf()).unwrap_or_default();
    let program = |p: &sysinfo::Process| Program {
        name: p.name().to_string_lossy().trim_end_matches(".exe").to_owned(),
        file: path(p.exe()),
        folder: path(p.cwd()),
        words: p.cmd().iter().take(WORDS).map(|w| w.to_string_lossy().into_owned()).collect(),
    };
    Ok(system.processes().values().map(program).collect())
}

/// Whether another disk or folder is mounted below this one. Deleting would empty it.
#[cfg(target_os = "linux")]
pub fn mounted_below(dir: &Path) -> bool {
    let table = std::fs::read_to_string("/proc/self/mounts").unwrap_or_default();
    table
        .lines()
        .filter_map(|l| l.split(' ').nth(1))
        .any(|at| Path::new(&at.replace("\\040", " ")).starts_with(dir))
}

#[cfg(not(target_os = "linux"))]
pub fn mounted_below(dir: &Path) -> bool {
    let own = disk(dir);
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                if disk(&e.path()) != own {
                    return true;
                }
                stack.push(e.path());
            }
        }
    }
    false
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
    fn tools_are_found_inside_other_programs() {
        let program = |name: &str, words: &[&str]| Program {
            name: name.into(),
            file: PathBuf::new(),
            folder: PathBuf::new(),
            words: words.iter().map(|w| w.to_string()).collect(),
        };
        let npm = program("node-22", &["node", "/usr/lib/node_modules/npm/bin/npm-cli.js", "run", "w"]);
        assert!(npm.is("npm") && npm.runs_scripts() && !npm.is("pip"));
        assert!(program("node-22", &["npm run w"]).is("npm"), "npm renames itself");
        assert!(program("python3.15", &["python3", "-m", "pip", "download", "x"]).is("pip"));
        assert!(!program("bash", &["bash", "script.sh"]).is("npm"));
    }

    #[cfg(unix)]
    #[test]
    fn a_disk_is_counted_once() {
        let t = tempfile::tempdir().unwrap();
        let (one, two) = (t.path().to_path_buf(), t.path().join("a"));
        std::fs::create_dir(&two).unwrap();
        let (single, double) = (free(std::slice::from_ref(&one)).unwrap(), free(&[one, two]).unwrap());
        assert!(double < single + single / 2);
    }

    #[test]
    fn network_folders_are_apart_and_memory_never_is() {
        let table = "/dev/null / btrfs rw 0 0\nnas:/x /mnt/my\\040nas nfs4 rw 0 0\ntmpfs /tmp tmpfs rw 0 0\n";
        let at = |p: &str| source(table, Path::new(p)).unwrap();
        assert!(at("/home").is_disjoint(&at("/mnt/my nas/a")));
        assert_eq!(at("/home"), at("/srv"));
        assert!(at("/tmp/x").contains("memory"));
        let table = format!("{table}/usr /vault fuse.gocryptfs rw 0 0\nportal /run/doc fuse.portal rw 0 0\n");
        assert_eq!(
            source(&table, Path::new("/vault/a")),
            source(&table, Path::new("/usr")),
            "it lies on that disk"
        );
        assert_eq!(source(&table, Path::new("/run/doc/x")), None);
        assert_eq!(
            source("disk.img /image fuse.fuse2fs rw 0 0\n", Path::new("/image")),
            None,
            "a relative image"
        );
        assert!(!apart(Path::new("/"), Path::new("/")) && !apart(Path::new("/"), Path::new("/dev/shm")));
    }

    #[test]
    fn compression_is_read_from_the_nearest_mount() {
        let table = "/dev/a / ext4 rw 0 0\n/dev/b /home btrfs rw,compress=zstd:1,ssd 0 0\n/dev/c /home/a\\040b xfs rw 0 0\n";
        let at = |p: &str| is_compressed(table, Path::new(p));
        assert!(at("/home/x"));
        assert!(!at("/home/a b/x") && !at("/srv") && !at("/homely"));
    }
}
