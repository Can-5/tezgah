use std::collections::HashSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::model::{Commit, Git, Repo};

/// Longest list sent to the window. Totals are always exact.
const SHOWN: usize = 200;

/// Without this a window would flash up on Windows for every command.
pub fn quiet(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(program);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
    c
}

/// Where Git for Windows is installed.
#[cfg(windows)]
pub fn home() -> Option<PathBuf> {
    let inner = PathBuf::from(line(Path::new("."), &["--exec-path"])?);
    inner.ancestors().find(|p| p.join("git-bash.exe").is_file()).map(Path::to_path_buf)
}

/// Runs git without network, prompts, hooks or writes to the index.
fn git<S: AsRef<OsStr>>(dir: &Path, args: &[S]) -> Result<Vec<u8>, String> {
    let mut c = quiet("git");
    c.arg("-C")
        .arg(dir)
        .args([
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "core.quotePath=false",
            // Would start the program that gpg.program names.
            "-c",
            "log.showSignature=false",
        ])
        .args(args);
    c.env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("LC_ALL", "C");
    // Set when started from a git hook or alias, and would point at another repository.
    c.env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_INDEX_FILE");
    let out = c.output().map_err(|e| format!("git: {e}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
    }
}

fn line(dir: &Path, args: &[&str]) -> Option<String> {
    let text = String::from_utf8_lossy(&git(dir, args).ok()?).trim().to_owned();
    (!text.is_empty()).then_some(text)
}

/// The state of a project, and the time of its last commit.
pub fn state(dir: &Path, others: &HashSet<PathBuf>) -> (Git, i64) {
    let own = crate::find::is_repo(dir);
    let top = match git(dir, &["rev-parse", "--show-toplevel"]) {
        Ok(out) => PathBuf::from(String::from_utf8_lossy(&out).trim_end_matches('\n')),
        Err(message) if own => return (Git::Failed { message }, 0),
        Err(_) => return (Git::None, 0),
    };
    // Being below a repository is no protection. It must track something here.
    if !own && !git(dir, &["ls-files", "-z", "--", "."]).is_ok_and(|o| !o.is_empty()) {
        return (Git::None, 0);
    }
    match read(dir, &top, own, others) {
        Ok(repo) => {
            let args: &[&str] = if own {
                &["log", "-1", "--format=%ct"]
            } else {
                &["log", "-1", "--format=%ct", "--", "."]
            };
            let time = line(dir, args).and_then(|t| t.parse().ok()).unwrap_or(0);
            (Git::Repo(Box::new(repo)), time)
        }
        Err(message) => (Git::Failed { message }, 0),
    }
}

fn read(dir: &Path, top: &Path, own: bool, others: &HashSet<PathBuf>) -> Result<Repo, String> {
    let mut r = Repo {
        inside: (!own).then(|| top.to_path_buf()),
        ..Repo::default()
    };
    r.branch = line(dir, &["symbolic-ref", "--short", "-q", "HEAD"]);
    r.commits = line(dir, &["rev-parse", "--verify", "-q", "HEAD"]).is_some();
    let remotes = line(dir, &["remote"]).unwrap_or_default();
    let name = remotes.lines().find(|n| *n == "origin").or(remotes.lines().next());
    // A remote on this disk goes with it. What it has is not safe.
    let away = |n: &&str| line(dir, &["remote", "get-url", n]).is_some_and(|u| !is_here(dir, &u));
    let away: Vec<&str> = remotes.lines().filter(away).collect();
    r.remote_here = name.is_some() && away.is_empty();
    let known: Vec<String> = away.iter().map(|n| format!("--remotes={n}")).collect();
    r.remote = name.and_then(|n| line(dir, &["remote", "get-url", n])).map(|u| without_login(&u));

    let mut log = vec!["log", "--format=%h%x1f%ct%x1f%s%x1e", "--branches"];
    if r.commits {
        log.push("HEAD");
    }
    if !known.is_empty() {
        log.push("--not");
        log.extend(known.iter().map(String::as_str));
    }
    if !own {
        log.extend(["--", "."]);
    }
    let text = git(dir, &log)?;
    for entry in String::from_utf8_lossy(&text)
        .split('\x1e')
        .map(str::trim)
        .filter(|e| !e.is_empty())
    {
        r.unpushed_total += 1;
        let mut parts = entry.splitn(3, '\x1f');
        if let (Some(id), Some(time), Some(subject)) = (parts.next(), parts.next(), parts.next())
            && r.unpushed.len() < SHOWN
        {
            r.unpushed.push(Commit {
                id: id.into(),
                subject: subject.into(),
                time: time.parse().unwrap_or(0),
            });
        }
    }

    if own {
        only_tagged(dir, &known, &mut r);
        hidden_changes(dir, &mut r);
    }

    // Repositories inside are looked at one by one. Here git would start with their settings, not ours.
    let args = [
        "status",
        "--porcelain=v1",
        "-z",
        "--untracked-files=normal",
        "--ignore-submodules=dirty",
        "--",
        ".",
    ];
    let status = git(dir, &args)?;
    let mut entries = status.split(|b| *b == 0);
    while let Some(e) = entries.next() {
        if e.len() < 4 {
            continue;
        }
        let (code, path) = (&e[..2], String::from_utf8_lossy(&e[3..]).into_owned());
        if code.contains(&b'R') || code.contains(&b'C') {
            // The old name follows as its own entry.
            entries.next();
        }
        let (list, total) = if code == b"??" {
            // Another project in this folder is shown by itself.
            let full = top.join(path.trim_end_matches('/'));
            if others.iter().any(|o| o != dir && o.starts_with(&full)) {
                continue;
            }
            (&mut r.untracked, &mut r.untracked_total)
        } else {
            (&mut r.changed, &mut r.changed_total)
        };
        *total += 1;
        if list.len() < SHOWN {
            list.push(path);
        }
    }
    // Stashes belong to the whole repository, so only its top shows them.
    if own {
        r.stashes = line(dir, &["stash", "list", "--format=%H"]).map_or(0, |s| s.lines().count());
    }
    Ok(r)
}

/// Commits made here that only a tag still reaches. Tags that came from elsewhere are left out, since nothing on this
/// disk says whether a tag was pushed.
fn only_tagged(dir: &Path, known: &[String], r: &mut Repo) {
    let mut args = vec!["log", "--format=%H%x1f%ct%x1f%s", "--tags", "--not", "--branches"];
    args.extend(known.iter().map(String::as_str));
    if r.commits {
        args.push("HEAD");
    }
    let Some(tagged) = line(dir, &args) else { return };
    let made = line(dir, &["log", "-g", "--format=%H", "HEAD"]).unwrap_or_default();
    let made: HashSet<&str> = made.lines().collect();
    for l in tagged.lines() {
        let mut parts = l.splitn(3, '\x1f');
        if let (Some(id), Some(time), Some(subject)) = (parts.next(), parts.next(), parts.next())
            && made.contains(id)
        {
            r.unpushed_total += 1;
            if r.unpushed.len() < SHOWN {
                r.unpushed.push(Commit {
                    id: id.chars().take(9).collect(),
                    subject: subject.into(),
                    time: time.parse().unwrap_or(0),
                });
            }
        }
    }
}

/// Files that git was told not to look at (skip-worktree, assume-unchanged), but that differ from the last commit.
fn hidden_changes(dir: &Path, r: &mut Repo) {
    let list = git(dir, &["ls-files", "-v", "-s", "-z"]).unwrap_or_default();
    let mut files = Vec::new();
    for entry in list.split(|b| *b == 0) {
        let entry = String::from_utf8_lossy(entry);
        // "S 100644 <id> 0<tab>path". Small letters and S are the marks.
        let Some((head, path)) = entry.split_once('\t') else { continue };
        let mut head = head.split(' ');
        let marked = head
            .next()
            .is_some_and(|m| m == "S" || m.starts_with(|c: char| c.is_ascii_lowercase()));
        if let (true, Some(id)) = (marked, head.nth(1))
            && std::fs::symlink_metadata(dir.join(path)).is_ok_and(|m| m.is_file())
        {
            files.push((id.to_owned(), path.to_owned()));
        }
    }
    for part in files.chunks(200) {
        let mut args = vec!["hash-object", "--no-filters", "--"];
        args.extend(part.iter().map(|(_, p)| p.as_str()));
        let ids = line(dir, &args).unwrap_or_default();
        let mut ids = ids.lines();
        for (id, path) in part {
            // No answer means unsure, and unsure means changed.
            if ids.next() != Some(id) {
                r.changed_total += 1;
                if r.changed.len() < SHOWN {
                    r.changed.push(path.clone());
                }
            }
        }
    }
}

/// Whether a remote address is a folder on the disk of the project.
fn is_here(dir: &Path, url: &str) -> bool {
    let path = match url.strip_prefix("file://") {
        Some(p) => p,
        None if url.contains("://") => return false,
        // host:folder, but not C:\folder.
        None if url.split('/').next().is_some_and(|h| h.contains(':')) && !(cfg!(windows) && url.as_bytes().get(1) == Some(&b':')) => {
            return false;
        }
        None => url,
    };
    !crate::platform::real(&dir.join(path)).is_ok_and(|p| crate::platform::apart(dir, &p))
}

/// Whether the copy of this folder would hold its whole history. A worktree keeps it elsewhere, a shared clone parts of it.
pub fn whole_history(dir: &Path) -> bool {
    let git = dir.join(".git");
    std::fs::symlink_metadata(&git).is_ok_and(|m| m.is_dir()) && !git.join("objects/info/alternates").exists()
}

/// Which of the folders hold at least one tracked file.
pub fn tracked(dir: &Path, folders: &[&Path]) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    for part in folders.chunks(500) {
        let relative = part.iter().filter_map(|f| f.strip_prefix(dir).ok());
        let mut args: Vec<&OsStr> = ["--literal-pathspecs", "ls-files", "-z", "--"].map(OsStr::new).to_vec();
        args.extend(relative.map(Path::as_os_str));
        let list = git(dir, &args)?;
        // Without --full-name the answers are relative to `dir`.
        for file in list.split(|b| *b == 0).filter(|f| !f.is_empty()) {
            let file = dir.join(String::from_utf8_lossy(file).as_ref());
            if let Some(f) = part.iter().find(|f| file.starts_with(f))
                && !out.contains(&f.to_path_buf())
            {
                out.push(f.to_path_buf());
            }
        }
    }
    Ok(out)
}

/// What git ignores in this project, relative to it. A folder that is ignored as a whole ends with /.
pub fn ignored_files(dir: &Path) -> Result<Vec<String>, String> {
    let args = [
        "ls-files",
        "-z",
        "--others",
        "--ignored",
        "--exclude-standard",
        "--directory",
        "--",
        ".",
    ];
    let list = git(dir, &args)?;
    let names = list.split(|b| *b == 0).filter(|n| !n.is_empty());
    Ok(names.map(|n| String::from_utf8_lossy(n).into_owned()).collect())
}

/// Whether git already ignores the file.
pub fn ignored(dir: &Path, file: &str) -> bool {
    git(dir, &["check-ignore", "-q", "--", file]).is_ok()
}

/// An address may hold a token: https://user:token@host/path.
fn without_login(url: &str) -> String {
    match url.split_once("://") {
        Some((scheme, rest)) => {
            let host_end = rest.find('/').unwrap_or(rest.len());
            let host = rest[..host_end].rsplit('@').next().unwrap_or("");
            format!("{scheme}://{host}{}", &rest[host_end..])
        }
        None => url.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::without_login;

    #[test]
    fn tokens_never_leave_the_address() {
        assert_eq!(without_login("https://me:ghp_x@github.com/a/b.git"), "https://github.com/a/b.git");
        assert_eq!(without_login("https://github.com/a/b@2"), "https://github.com/a/b@2");
        assert_eq!(without_login("git@github.com:a/b.git"), "git@github.com:a/b.git");
        assert_eq!(without_login("https://token@host"), "https://host");
    }
}
