use std::collections::HashSet;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, BufReader, BufWriter, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use serde::{Deserialize, Serialize};

use crate::{find, platform, scan};

/// A copy of a project on another disk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Backup {
    pub file: PathBuf,
    /// Unix seconds when copying began. Anything that changed later is not in it.
    pub time: i64,
    /// Size of the file, so that a damaged one is noticed.
    pub bytes: u64,
    /// The state of the project at that moment, as `scan::Walk::state`.
    pub state: u64,
}

impl Backup {
    /// A drive that is not plugged in keeps its copy. One that is there without the file has lost it.
    pub fn may_exist(&self, project: &Path) -> bool {
        if let Ok(m) = fs::metadata(&self.file) {
            return m.is_file() && m.len() == self.bytes;
        }
        let mut above = self.file.ancestors().skip(1);
        if above.next().is_some_and(Path::is_dir) {
            return false;
        }
        // The folder is gone too. If what is left of the path is still another disk, that disk is plugged in.
        !above.find(|p| p.is_dir()).is_some_and(|p| platform::apart(project, p))
    }
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Saved {
    pub backup: Backup,
    pub files: u64,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "code", content = "detail", rename_all = "snake_case")]
pub enum BackupError {
    /// Not a project below a folder the user chose.
    NotAllowed,
    /// The target lies on the disk of the project, or in memory.
    SameDisk,
    Stopped,
    /// This file could not be read, or changed at that moment.
    Unreadable(String),
    Failed(String),
}

impl From<io::Error> for BackupError {
    fn from(e: io::Error) -> Self {
        Self::Failed(e.to_string())
    }
}

/// Packs a project with its history into one file on another disk and reads it back.
/// Leftovers and other projects inside it stay out. `offset` is the local time minus UTC in seconds, for the date in
/// the name. `progress` gets the bytes read so far.
pub fn backup(
    project: &Path,
    roots: &[PathBuf],
    target: &Path,
    offset: i64,
    stop: &AtomicBool,
    progress: impl FnMut(u64),
) -> Result<Saved, BackupError> {
    let known = || platform::real(project).is_ok_and(|p| p == project);
    let projects: HashSet<PathBuf> = find::projects(roots).into_iter().collect();
    if !known() || !projects.contains(project) {
        return Err(BackupError::NotAllowed);
    }
    let target = platform::real(target)?;
    if !platform::apart(project, &target) {
        return Err(BackupError::SameDisk);
    }
    pack(project, &projects, &target, offset, stop, progress)
}

fn pack(
    project: &Path,
    others: &HashSet<PathBuf>,
    target: &Path,
    offset: i64,
    stop: &AtomicBool,
    progress: impl FnMut(u64),
) -> Result<Saved, BackupError> {
    let time = platform::now();
    let name = project.file_name().ok_or(BackupError::NotAllowed)?;
    let (file, part) = free_name(target, &name.to_string_lossy(), time + offset);
    let mut unfinished = Unfinished(Some(part.clone()));
    // Settled before copying: whatever changes meanwhile then counts as changed.
    let seen = scan::survey(project, others);
    let left: HashSet<PathBuf> = seen.leftovers.into_iter().map(|l| l.path).chain(others.iter().cloned()).collect();
    let files = write(project, Path::new(name), &left, &part, stop, progress)?;
    if read_back(&part, stop)? != files {
        return Err(BackupError::Failed("the copy is not complete".into()));
    }
    fs::rename(&part, &file)?;
    unfinished.0 = None;
    // Without this a power cut could forget the new name. Not every file system can do it.
    #[cfg(unix)]
    let _ = File::open(target).and_then(|d| d.sync_all());
    Ok(Saved {
        backup: Backup {
            bytes: fs::metadata(&file)?.len(),
            state: seen.state,
            file,
            time,
        },
        files,
    })
}

/// Removes a half-written copy, however the function ends.
struct Unfinished(Option<PathBuf>);

impl Drop for Unfinished {
    fn drop(&mut self) {
        if let Some(p) = &self.0 {
            let _ = fs::remove_file(p);
        }
    }
}

/// An earlier copy is never written over.
fn free_name(target: &Path, project: &str, time: i64) -> (PathBuf, PathBuf) {
    // USB drives often have a file system that does not take these.
    let name: String = project
        .chars()
        .map(|c| if c.is_control() || r#"\/:*?"<>|"#.contains(c) { '_' } else { c })
        .collect();
    let (y, m, d) = date(time);
    let mut n = 1;
    loop {
        let more = if n == 1 { String::new() } else { format!("-{n}") };
        let base = format!("{name}-{y}-{m:02}-{d:02}{more}.tar.zst");
        let (file, part) = (target.join(&base), target.join(format!("{base}.part")));
        if !file.exists() && !part.exists() {
            return (file, part);
        }
        n += 1;
    }
}

/// Year, month and day in UTC, after Howard Hinnant's civil_from_days.
fn date(time: i64) -> (i64, i64, i64) {
    let z = time.div_euclid(86400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, doy - (153 * mp + 2) / 5 + 1)
}

fn write(
    project: &Path,
    top: &Path,
    left: &HashSet<PathBuf>,
    part: &Path,
    stop: &AtomicBool,
    mut progress: impl FnMut(u64),
) -> Result<u64, BackupError> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    // The copy holds passwords such as .env, so nobody else may read it.
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut zip = zstd::Encoder::new(BufWriter::new(options.open(part)?), 3)?;
    zip.include_checksum(true)?;
    let mut tar = tar::Builder::new(zip);
    let (mut count, mut done) = (0, 0);
    let mut stack = vec![(project.to_path_buf(), false)];
    while let Some((dir, history)) = stack.pop() {
        let inside = |p: &Path| top.join(p.strip_prefix(project).unwrap_or(p));
        let lost = |p: &Path| BackupError::Unreadable(inside(p).display().to_string());
        // Folders are kept too: an empty one can matter, and git needs its own.
        let mut header = header(&fs::symlink_metadata(&dir)?);
        tar.append_data(&mut header, inside(&dir), io::empty())?;
        count += 1;
        for e in fs::read_dir(&dir).map_err(|_| lost(&dir))? {
            if stop.load(Relaxed) {
                return Err(BackupError::Stopped);
            }
            let path = e?.path();
            let m = fs::symlink_metadata(&path).map_err(|_| lost(&path))?;
            let mut header = self::header(&m);
            if m.is_dir() {
                if history || !left.contains(&path) {
                    let git = path.file_name().is_some_and(|n| n == ".git");
                    stack.push((path, history || git));
                }
                continue;
            } else if m.is_symlink() {
                let to = fs::read_link(&path).map_err(|_| lost(&path))?;
                header.set_entry_type(tar::EntryType::Symlink);
                header.set_size(0);
                tar.append_link(&mut header, inside(&path), to)?;
            } else if m.is_file() {
                let mut reader = Exactly {
                    from: File::open(&path).map_err(|_| lost(&path))?,
                    left: m.len(),
                };
                tar.append_data(&mut header, inside(&path), &mut reader)
                    .map_err(|e| match e.kind() {
                        io::ErrorKind::UnexpectedEof => lost(&path),
                        _ => e.into(),
                    })?;
            } else {
                // A socket or pipe of a running program holds nothing to keep.
                continue;
            }
            count += 1;
            done += m.len();
            progress(done);
        }
    }
    let out = tar.into_inner()?.finish()?;
    out.into_inner().map_err(|e| e.into_error())?.sync_all()?;
    Ok(count)
}

fn header(m: &Metadata) -> tar::Header {
    let mut h = tar::Header::new_gnu();
    h.set_metadata_in_mode(m, tar::HeaderMode::Complete);
    // Whose files these were says nothing on another computer.
    h.set_uid(0);
    h.set_gid(0);
    // Many programs cannot read a date before 1970 in this format.
    h.set_mtime(u64::try_from(platform::changed(m)).unwrap_or(0));
    h
}

/// Gives exactly the length that the header promises. A file that shrank meanwhile is an error, not a hole.
struct Exactly {
    from: File,
    left: u64,
}

impl Read for Exactly {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let most = buffer.len().min(usize::try_from(self.left).unwrap_or(usize::MAX));
        let n = self.from.read(&mut buffer[..most])?;
        if n == 0 && most > 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        self.left -= n as u64;
        Ok(n)
    }
}

/// Reads the whole copy again and counts what is in it. The checksum in the file finds damage.
fn read_back(file: &Path, stop: &AtomicBool) -> Result<u64, BackupError> {
    let mut tar = tar::Archive::new(zstd::Decoder::new(BufReader::new(File::open(file)?))?);
    let mut count = 0;
    for e in tar.entries()? {
        if stop.load(Relaxed) {
            return Err(BackupError::Stopped);
        }
        io::copy(&mut e?, &mut io::sink())?;
        count += 1;
    }
    // The checksum comes last, after the end of the list.
    io::copy(&mut tar.into_inner(), &mut io::sink())?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_right() {
        assert_eq!(date(0), (1970, 1, 1));
        assert_eq!(date(1_709_164_800), (2024, 2, 29));
        assert_eq!(date(1_798_761_600), (2027, 1, 1));
    }

    /// Windows takes no colon in names.
    const NAME: &str = if cfg!(windows) { "a ğ" } else { "a: ğ" };

    fn project() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let t = tempfile::tempdir().unwrap();
        let (p, out) = (t.path().join(NAME), t.path().join("usb"));
        fs::create_dir(&p).unwrap();
        let init = std::process::Command::new("git").arg("init").current_dir(&p).output().unwrap();
        assert!(init.status.success());
        for f in [
            "Cargo.toml",
            ".env",
            ".git/target/Cargo.toml",
            "target/debug/big",
            "src/ü.rs",
            "inner/go.mod",
        ] {
            fs::create_dir_all(p.join(f).parent().unwrap()).unwrap();
            fs::write(p.join(f), f).unwrap();
        }
        fs::create_dir_all(p.join("empty")).unwrap();
        fs::create_dir(&out).unwrap();
        (t, p, out)
    }

    #[test]
    fn a_copy_holds_the_work_and_can_be_unpacked() {
        let (t, p, out) = project();
        #[cfg(unix)]
        std::os::unix::fs::symlink("/etc/passwd", p.join("link")).unwrap();
        let others = [p.join("inner")].into();
        let go = || pack(&p, &others, &out, 0, &AtomicBool::new(false), |_| {}).unwrap();
        let (one, two) = (go(), go());
        assert_ne!(one.backup.file, two.backup.file, "an earlier copy stays");
        assert_eq!(fs::read_dir(&out).unwrap().count(), 2, "nothing unfinished stays");
        #[cfg(unix)]
        assert_eq!(
            std::os::unix::fs::PermissionsExt::mode(&fs::metadata(&one.backup.file).unwrap().permissions()) & 0o777,
            0o600
        );

        let back = t.path().join("back");
        tar::Archive::new(zstd::Decoder::new(File::open(&one.backup.file).unwrap()).unwrap())
            .unpack(&back)
            .unwrap();
        let back = back.join(NAME);
        for f in ["Cargo.toml", ".env", ".git/target/Cargo.toml", "src/ü.rs"] {
            assert_eq!(fs::read_to_string(back.join(f)).unwrap(), f);
        }
        assert!(back.join("empty").is_dir() && back.join(".git/HEAD").is_file());
        assert!(!back.join("target").exists() && !back.join("inner").exists());
        #[cfg(unix)]
        assert_eq!(
            fs::read_link(back.join("link")).unwrap(),
            Path::new("/etc/passwd"),
            "a link is kept as a link"
        );
    }

    #[test]
    fn a_damaged_or_stopped_copy_is_noticed() {
        let (_t, p, out) = project();
        let none = HashSet::new();
        assert_eq!(pack(&p, &none, &out, 0, &AtomicBool::new(true), |_| {}), Err(BackupError::Stopped));
        assert_eq!(fs::read_dir(&out).unwrap().count(), 0);

        let s = pack(&p, &none, &out, 0, &AtomicBool::new(false), |_| {}).unwrap();
        let mut bytes = fs::read(&s.backup.file).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        fs::write(&s.backup.file, bytes).unwrap();
        assert!(read_back(&s.backup.file, &AtomicBool::new(false)).is_err());
    }

    #[test]
    fn only_a_missing_file_in_a_present_folder_is_gone() {
        let t = tempfile::tempdir().unwrap();
        let at = |f: &str| Backup {
            file: t.path().join(f),
            time: 0,
            bytes: 1,
            state: 0,
        };
        fs::write(t.path().join("a"), "x").unwrap();
        let p = t.path();
        assert!(at("a").may_exist(p) && at("unplugged/a").may_exist(p) && !at("b").may_exist(p));
        fs::write(p.join("a"), "").unwrap();
        assert!(!at("a").may_exist(p), "emptied");
    }
}
