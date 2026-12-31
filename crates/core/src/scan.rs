use std::collections::{HashMap, HashSet};
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{MAIN_SEPARATOR, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::thread;

use crate::backup::Backup;
use crate::model::{Git, Ignored, Inner, Leftover, Project, Risk};
use crate::{find, git, leftovers, platform};

/// Looks at every project below the roots, several at a time. `found` gets each result and the total number.
/// `backups` are the copies made earlier. Returns false when stopped.
pub fn scan(roots: &[PathBuf], backups: &HashMap<PathBuf, Backup>, stop: &AtomicBool, found: impl Fn(Project, usize) + Sync) -> bool {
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
                    found(look(path, &all, backups.get(path)), list.len());
                }
            });
        }
    });
    !stop.load(Relaxed)
}

/// The state of a project as a backup remembers it.
pub fn state(project: &Path, roots: &[PathBuf]) -> u64 {
    survey(project, &find::projects(roots).into_iter().collect()).state
}

fn look(path: &Path, all: &HashSet<PathBuf>, backup: Option<&Backup>) -> Project {
    let (git, committed) = git::state(path, all);
    let mut w = survey(path, all);
    if git != Git::None {
        w.secrets.retain(|s| !git::ignored(path, s));
    }
    let mut ignored = Vec::new();
    if matches!(git, Git::Repo(_)) {
        // Found out from git and not from the walk: only git knows its rules.
        match git::ignored_files(path) {
            Ok(names) => ignored = kept_out(path, all, &w.leftovers, names),
            Err(_) => w.unreadable += 1,
        }
    }
    ignored.sort_by_key(|i| std::cmp::Reverse(i.bytes));
    let (ignored_total, ignored_bytes) = (ignored.len(), ignored.iter().map(|i| i.bytes).sum());
    ignored.truncate(200);

    let mut inner: Vec<Inner> = Vec::new();
    for repo in &w.inner {
        let (git, _) = git::state(repo, all);
        let risk = risk(&git, 1);
        if risk != Risk::Safe {
            inner.push(Inner {
                name: inside(path, repo),
                risk,
            });
        }
    }
    inner.sort_by_key(|i| i.risk);
    let own = risk(&git, w.files);
    let mut risk = inner.first().map_or(own, |i| own.min(i.risk));

    let backup = backup.filter(|b| b.may_exist(path)).cloned();
    // History that lies in another folder is not in the copy.
    let complete = |dir: &Path, git: &Git| match git {
        Git::Repo(r) if dir.join(".git").is_dir() => git::whole_history(dir) || (r.unpushed_total + r.stashes == 0 && !shares(dir)),
        Git::Repo(r) => r.unpushed_total + r.stashes == 0,
        _ => true,
    };
    if risk != Risk::Safe && complete(path, &git) && w.unreadable == 0 && backup.as_ref().is_some_and(|b| b.state == w.state) {
        risk = Risk::BackedUp;
    }
    w.leftovers.sort_by_key(|l| std::cmp::Reverse(l.bytes));
    w.secrets.sort();
    Project {
        name: path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned(),
        path: path.to_path_buf(),
        risk,
        git,
        work_bytes: w.bytes,
        files: w.files,
        leftovers: w.leftovers,
        compressed: platform::compressed(path),
        ignored,
        ignored_total,
        ignored_bytes,
        inner,
        backup,
        last_activity: committed.max(w.newest),
        secrets: w.secrets,
        unreadable: w.unreadable,
    }
}

fn shares(dir: &Path) -> bool {
    dir.join(".git/objects/info/alternates").exists()
}

/// What git ignores, without leftovers and without other projects, which are shown by themselves.
fn kept_out(root: &Path, all: &HashSet<PathBuf>, leftovers: &[Leftover], names: Vec<String>) -> Vec<Ignored> {
    let apart = |p: &Path| all.contains(p) || leftovers.iter().any(|l| p.starts_with(&l.path));
    let mut out = Vec::new();
    for name in names {
        let path = root.join(name.trim_end_matches('/'));
        if apart(&path) || path == root {
            continue;
        }
        let (mut bytes, mut files) = (0, 0);
        let mut stack = vec![path];
        while let Some(p) = stack.pop() {
            let Ok(m) = fs::symlink_metadata(&p) else { continue };
            if !m.is_dir() {
                bytes += platform::space(&m);
                files += 1;
            } else if !apart(&p) {
                stack.extend(fs::read_dir(&p).into_iter().flatten().flatten().map(|e| e.path()));
            }
        }
        if files > 0 {
            out.push(Ignored { name, bytes });
        }
    }
    out
}

fn risk(git: &Git, files: u64) -> Risk {
    match git {
        Git::None if files == 0 => Risk::Safe,
        Git::None => Risk::OnlyHere,
        Git::Failed { .. } => Risk::Unknown,
        Git::Repo(r) if (r.remote.is_none() || r.remote_here) && files > 0 => Risk::OnlyHere,
        Git::Repo(r) if r.unpushed_total > 0 || r.stashes > 0 => Risk::Unpushed,
        Git::Repo(r) if r.changed_total + r.untracked_total > 0 => Risk::Uncommitted,
        Git::Repo(_) => Risk::Safe,
    }
}

#[derive(Default)]
pub struct Walk {
    bytes: u64,
    files: u64,
    newest: i64,
    /// Changes with every change to the work or to branches, commits and stashes.
    pub state: u64,
    pub leftovers: Vec<Leftover>,
    /// Folders with a repository of their own, but for the project itself.
    inner: Vec<PathBuf>,
    secrets: Vec<String>,
    unreadable: u64,
}

/// Looks through a project and settles what in it is work and what a leftover. Backups rely on the same answer.
pub fn survey(root: &Path, all: &HashSet<PathBuf>) -> Walk {
    let mut keep = HashSet::new();
    loop {
        let w = walk(root, all, &keep);
        let folders: Vec<&Path> = w.leftovers.iter().map(|l| l.path.as_path()).collect();
        let tracked = match git::tracked(root, &folders) {
            Ok(tracked) => tracked,
            // Without any repository nothing can be tracked. Otherwise unsure means work.
            Err(_) if !root.ancestors().any(find::is_repo) => Vec::new(),
            Err(_) => folders.iter().map(|f| f.to_path_buf()).collect(),
        };
        if tracked.is_empty() {
            return w;
        }
        // Counted as work, and inside them may be real leftovers.
        keep.extend(tracked);
    }
}

/// Git writes / everywhere, and so do the suggested commands.
fn inside(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace(MAIN_SEPARATOR, "/")
}

fn walk(root: &Path, all: &HashSet<PathBuf>, keep: &HashSet<PathBuf>) -> Walk {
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
            if name == ".git" && dir != root && !history {
                w.inner.push(dir.clone());
            }
            if m.is_dir() {
                if history {
                    stack.push((path, true));
                } else if all.contains(&path) {
                    // Shown by itself.
                } else if let Some(kind) = leftovers::classify(&path)
                    && !keep.contains(&path)
                    && !leftovers::holds_repo(&path)
                {
                    let (bytes, unreadable) = leftovers::size(&path);
                    w.unreadable += unreadable;
                    w.leftovers.push(Leftover {
                        name: inside(root, &path),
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
            // Most files in .git change when it is only read. These change with branches, commits and stashes.
            let tells = || {
                matches!(name.as_str(), "HEAD" | "packed-refs")
                    || dir.strip_prefix(root).unwrap_or(&dir).iter().any(|d| d == "logs" || d == "refs")
            };
            if !history || tells() {
                let mut h = DefaultHasher::new();
                (
                    path.strip_prefix(root).unwrap_or(&path),
                    m.len(),
                    platform::changed(&m),
                    platform::touched(&m),
                )
                    .hash(&mut h);
                // A sum, because folders are not read in a fixed order.
                w.state = w.state.wrapping_add(h.finish());
            }
            if history || (name == ".git" && dir == root) {
                continue;
            }
            w.files += 1;
            // Clocks can be wrong, and a date in the future would stay on top for ever.
            let changed = platform::changed(&m);
            if changed <= platform::now() {
                w.newest = w.newest.max(changed);
            }
            if m.is_file() && is_secret(&name) {
                w.secrets.push(inside(root, &path));
            }
        }
    }
    w
}

fn is_secret(name: &str) -> bool {
    let sample = [".example", ".sample", ".template", ".dist"].iter().any(|s| name.ends_with(s));
    let env = name == ".env" || name.starts_with(".env.");
    let key = ["id_rsa", "id_ed25519", "id_ecdsa", "credentials.json", ".netrc", ".npmrc"].contains(&name);
    let store = [".keystore", ".jks", ".p12", ".pfx"].iter().any(|s| name.ends_with(s));
    !sample && (env || key || store)
}
