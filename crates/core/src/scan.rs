use std::collections::HashSet;
use std::fs;
use std::path::{MAIN_SEPARATOR, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::thread;

use crate::model::{Git, Leftover, Project, Risk};
use crate::{find, git, leftovers, platform};

/// Looks at every project below the roots, several at a time. `found` gets each result and the total number.
/// Returns false when stopped.
pub fn scan(roots: &[PathBuf], stop: &AtomicBool, found: impl Fn(Project, usize) + Sync) -> bool {
    let list = find::projects(roots);
    let all: HashSet<PathBuf> = list.iter().cloned().collect();
    let next = AtomicUsize::new(0);
    let threads = thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 8);
    thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                while !stop.load(Relaxed)
                    && let Some(path) = list.get(next.fetch_add(1, Relaxed))
                {
                    found(look(path, &all), list.len());
                }
            });
        }
    });
    !stop.load(Relaxed)
}

fn look(path: &Path, all: &HashSet<PathBuf>) -> Project {
    let mut w = walk(path, all);
    let (git, committed) = git::state(path, all);
    if git != Git::None {
        let folders: Vec<&Path> = w.leftovers.iter().map(|l| l.path.as_path()).collect();
        // Unsure means not offered.
        match git::tracked(path, &folders) {
            Ok(tracked) => w.leftovers.retain(|l| !tracked.contains(&l.path)),
            Err(_) => w.leftovers.clear(),
        }
        w.secrets.retain(|s| !git::ignored(path, s));
    }
    w.leftovers.sort_by_key(|l| std::cmp::Reverse(l.bytes));
    w.secrets.sort();
    w.secrets.truncate(20);
    Project {
        name: path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned(),
        path: path.to_path_buf(),
        risk: risk(&git, w.files),
        git,
        work_bytes: w.bytes,
        files: w.files,
        leftovers: w.leftovers,
        compressed: platform::compressed(path),
        last_activity: committed.max(w.newest),
        secrets: w.secrets,
        unreadable: w.unreadable,
    }
}

fn risk(git: &Git, files: u64) -> Risk {
    match git {
        Git::None if files == 0 => Risk::Safe,
        Git::None => Risk::OnlyHere,
        Git::Failed { .. } => Risk::Unknown,
        Git::Repo(r) if r.remote.is_none() && files > 0 => Risk::OnlyHere,
        Git::Repo(r) if r.unpushed_total > 0 || r.stashes > 0 => Risk::Unpushed,
        Git::Repo(r) if r.changed_total + r.untracked_total > 0 => Risk::Uncommitted,
        Git::Repo(_) => Risk::Safe,
    }
}

#[derive(Default)]
struct Walk {
    bytes: u64,
    files: u64,
    newest: i64,
    leftovers: Vec<Leftover>,
    secrets: Vec<String>,
    unreadable: u64,
}

fn walk(root: &Path, all: &HashSet<PathBuf>) -> Walk {
    let mut w = Walk::default();
    let mut stack = vec![(root.to_path_buf(), false)];
    while let Some((dir, history)) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            w.unreadable += 1;
            continue;
        };
        for e in entries.flatten() {
            let Ok(m) = e.metadata() else { continue };
            let path = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            // Git writes / everywhere, and so do the suggested commands.
            let inside = || {
                path.strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace(MAIN_SEPARATOR, "/")
            };
            if m.is_dir() {
                if history {
                    stack.push((path, true));
                } else if all.contains(&path) {
                    // Shown by itself.
                } else if let Some(kind) = leftovers::classify(&path) {
                    let (bytes, unreadable) = leftovers::size(&path);
                    w.unreadable += unreadable;
                    w.leftovers.push(Leftover {
                        name: inside(),
                        kind,
                        bytes,
                        path,
                    });
                } else {
                    stack.push((path, name == ".git"));
                }
                continue;
            }
            w.bytes += platform::space(&m);
            if history || (name == ".git" && dir == root) {
                continue;
            }
            w.files += 1;
            // Clocks can be wrong, and a date in the future would stay on top for ever.
            let changed = platform::changed(&m);
            if changed <= now() {
                w.newest = w.newest.max(changed);
            }
            if m.is_file() && is_secret(&name) {
                w.secrets.push(inside());
            }
        }
    }
    w
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(i64::MAX, |d| d.as_secs() as i64)
}

fn is_secret(name: &str) -> bool {
    let sample = [".example", ".sample", ".template", ".dist"].iter().any(|s| name.ends_with(s));
    let env = name == ".env" || name.starts_with(".env.");
    let key = ["id_rsa", "id_ed25519", "id_ecdsa", "credentials.json", ".netrc", ".npmrc"].contains(&name);
    let store = [".keystore", ".jks", ".p12", ".pfx"].iter().any(|s| name.ends_with(s));
    !sample && (env || key || store)
}
