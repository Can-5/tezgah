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
    r.remote = name.and_then(|n| line(dir, &["remote", "get-url", n])).map(|u| without_login(&u));

    let mut log = vec!["log", "--format=%h%x1f%ct%x1f%s%x1e", "--branches"];
    if r.commits {
        log.push("HEAD");
    }
    log.extend(["--not", "--remotes"]);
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

    let status = git(dir, &["status", "--porcelain=v1", "-z", "--untracked-files=normal", "--", "."])?;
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
