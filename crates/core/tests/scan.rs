use std::collections::HashMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use tempfile::TempDir;
use tezgah_core::*;

#[cfg(unix)]
use std::os::unix::fs::symlink;
// Windows lets only developers make links, and the CI machines count as such.
#[cfg(windows)]
use std::os::windows::fs::symlink_dir as symlink;

/// A program that only waits.
fn sleeper(folder: &Path) -> std::process::Child {
    let (name, args): (&str, &[&str]) = if cfg!(windows) {
        ("ping", &["-n", "30", "127.0.0.1"])
    } else {
        ("sleep", &["30"])
    };
    let mut c = Command::new(name);
    c.args(args).current_dir(folder).stdout(std::process::Stdio::null());
    c.spawn().unwrap()
}

/// Removes a link, not what it points to.
fn unlink(link: &Path) {
    if cfg!(windows) {
        fs::remove_dir(link).unwrap()
    } else {
        fs::remove_file(link).unwrap()
    }
}

struct Desk(TempDir, HashMap<PathBuf, Backup>);

impl Desk {
    fn new() -> Self {
        Self(TempDir::new().unwrap(), HashMap::new())
    }
    fn path(&self, p: &str) -> PathBuf {
        p.split('/').fold(real(self.0.path()).unwrap(), |at, part| at.join(part))
    }
    fn file(&self, p: &str, text: &str) {
        let f = self.path(p);
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(f, text).unwrap();
    }
    fn git(&self, dir: &str, args: &[&str]) {
        let mut c = Command::new("git");
        c.arg("-C")
            .arg(self.path(dir))
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "init.defaultBranch=main"])
            .args(args);
        let out = c
            .env("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" })
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    }
    /// A repository with one commit, pushed to a remote on the same disk.
    fn pushed(&self, name: &str) {
        self.file(&format!("work/{name}/Cargo.toml"), "x");
        self.git(&format!("work/{name}"), &["init"]);
        self.commit(name, "first");
        let remote = self.path(&format!("remotes/{name}.git"));
        fs::create_dir_all(&remote).unwrap();
        self.git(&format!("remotes/{name}.git"), &["init", "--bare"]);
        self.git(&format!("work/{name}"), &["remote", "add", "origin", remote.to_str().unwrap()]);
        self.git(&format!("work/{name}"), &["push", "-u", "origin", "main"]);
        // Pushes still go to the folder, but the address is that of another computer.
        self.git(
            &format!("work/{name}"),
            &["config", "remote.origin.pushurl", remote.to_str().unwrap()],
        );
        self.git(
            &format!("work/{name}"),
            &["remote", "set-url", "origin", "https://example.org/x.git"],
        );
    }
    fn commit(&self, name: &str, text: &str) {
        self.git(&format!("work/{name}"), &["add", "-A"]);
        self.git(&format!("work/{name}"), &["commit", "--allow-empty", "-m", text]);
    }
    fn roots(&self) -> Vec<PathBuf> {
        vec![self.path("work")]
    }
    fn scan(&self) -> Vec<Project> {
        let out = Mutex::new(Vec::new());
        assert!(scan(&self.roots(), &self.1, &AtomicBool::new(false), |p, _| out
            .lock()
            .unwrap()
            .push(p)));
        let mut out = out.into_inner().unwrap();
        out.sort_by(|a, b| a.path.cmp(&b.path));
        out
    }
    fn one(&self, name: &str) -> Project {
        let all = self.scan();
        let names: Vec<_> = all.iter().map(|p| p.name.clone()).collect();
        all.into_iter()
            .find(|p| p.name == name)
            .unwrap_or_else(|| panic!("{name} is not in {names:?}"))
    }
    fn repo(&self, name: &str) -> Repo {
        match self.one(name).git {
            Git::Repo(r) => *r,
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn risk_follows_the_state_of_the_repository() {
    let d = Desk::new();
    d.pushed("a");
    assert_eq!(d.one("a").risk, Risk::Safe);

    d.file("work/a/new name.txt", "x");
    let r = d.repo("a");
    assert_eq!((d.one("a").risk, r.untracked), (Risk::Uncommitted, vec!["new name.txt".to_owned()]));

    d.git("work/a", &["mv", "Cargo.toml", "ü.toml"]);
    let r = d.repo("a");
    assert_eq!(
        (r.changed, r.untracked_total),
        (vec!["ü.toml".to_owned()], 1),
        "a rename is one change"
    );

    d.commit("a", "second: ğ");
    let r = d.repo("a");
    assert_eq!(
        (d.one("a").risk, r.unpushed_total, r.unpushed[0].subject.as_str()),
        (Risk::Unpushed, 1, "second: ğ")
    );

    d.git("work/a", &["push"]);
    assert_eq!(d.one("a").risk, Risk::Safe);
}

#[test]
fn work_outside_the_current_branch_is_not_forgotten() {
    let d = Desk::new();
    d.pushed("a");
    d.git("work/a", &["checkout", "-b", "idea"]);
    d.commit("a", "on a branch");
    d.git("work/a", &["checkout", "main"]);
    assert_eq!(d.repo("a").unpushed_total, 1);

    d.pushed("b");
    d.git("work/b", &["checkout", "--detach"]);
    d.commit("b", "on no branch");
    assert_eq!((d.repo("b").branch, d.repo("b").unpushed_total), (None, 1));

    d.pushed("c");
    d.file("work/c/Cargo.toml", "changed");
    d.git("work/c", &["stash"]);
    assert_eq!((d.one("c").risk, d.repo("c").stashes), (Risk::Unpushed, 1));
}

#[test]
fn projects_without_another_copy() {
    let d = Desk::new();
    d.file("work/plain/main.py", "x");
    d.file("work/plain/.env", "KEY=1");
    d.file("work/plain/.env.example", "KEY=");
    assert_eq!((d.one("plain").risk, d.one("plain").git), (Risk::OnlyHere, Git::None));
    assert_eq!(d.one("plain").secrets, [".env"]);

    d.git("work/plain", &["init"]);
    assert_eq!(
        (d.one("plain").risk, d.repo("plain").commits),
        (Risk::OnlyHere, false),
        "no commit yet"
    );
    d.file("work/plain/.gitignore", ".env");
    assert!(d.one("plain").secrets.is_empty(), "an ignored secret is fine");

    d.file("work/broken/.git", "nonsense");
    assert!(matches!(d.one("broken").git, Git::Failed { .. }));
    assert_eq!(d.one("broken").risk, Risk::Unknown);
}

#[test]
fn folders_in_a_larger_repository() {
    let d = Desk::new();
    d.pushed("a");
    d.file("work/kept/package.json", "{}");
    d.file("work/loose/package.json", "{}");
    d.git("work", &["init"]);
    d.git("work", &["add", "kept"]);
    d.git("work", &["commit", "-m", "kept"]);
    let names: Vec<_> = d.scan().into_iter().map(|p| p.name).collect();
    assert_eq!(names, ["work", "a", "kept", "loose"]);
    assert_eq!(d.repo("kept").inside, Some(d.path("work")));
    assert_eq!(d.repo("kept").unpushed_total, 1);
    assert_eq!(d.one("loose").git, Git::None, "the outer repository does not know this folder");
    assert_eq!(d.repo("work").untracked_total, 0, "other projects are not files of the outer one");
    assert_eq!(d.one("work").files, 0);
}

#[test]
fn nested_folders_and_links() {
    let d = Desk::new();
    d.file("work/group/deep/x/go.mod", "x");
    d.file("work/x/package.json", "{}");
    d.file("work/x/packages/y/package.json", "{}");
    d.file("elsewhere/go.mod", "x");
    symlink(d.path("elsewhere"), d.path("work/link")).unwrap();
    symlink(if cfg!(windows) { "C:\\" } else { "/" }, d.path("work/x/disk")).unwrap();
    let paths: Vec<_> = d.scan().into_iter().map(|p| p.path).collect();
    assert_eq!(paths, [d.path("work/group/deep/x"), d.path("work/x")]);
}

#[test]
fn leftovers_need_proof() {
    let d = Desk::new();
    let big = "x".repeat(100_000);
    d.pushed("a");
    for f in [
        "target/debug/a",
        "docs/target/keep",
        "ui/node_modules/p/i.js",
        "dist/release.zip",
        "src/__pycache__/m.pyc",
        "dist/App/node_modules/p/i.js",
        "image/usr/lib/python3/__pycache__/m.pyc",
    ] {
        d.file(&format!("work/a/{f}"), &big);
    }
    d.file("work/a/ui/package.json", "{}");
    // A packed application and a system image are finished work, though they look the same inside.
    d.file("work/a/dist/App/package.json", "{}");
    fs::hard_link(d.path("work/a/target/debug/a"), d.path("work/a/target/debug/b")).unwrap();
    fs::hard_link(d.path("work/a/ui/node_modules/p/i.js"), d.path("store")).unwrap();
    let mut found: Vec<_> = d
        .one("a")
        .leftovers
        .into_iter()
        .map(|l| (l.name, l.kind, l.bytes / 50_000))
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    let want = [
        ("src/__pycache__", LeftoverKind::Cache, 2),
        ("target", LeftoverKind::Build, 2),
        // Its only file is also in the store, so nothing would come free.
        ("ui/node_modules", LeftoverKind::Packages, 0),
    ];
    assert_eq!(found, want.map(|(n, k, b)| (n.to_owned(), k, b)));
}

#[test]
fn removing_is_refused_unless_everything_fits() {
    let d = Desk::new();
    d.pushed("a");
    let make = |p: &str| {
        d.file(&format!("{p}/f"), "0123456789");
        d.path(p)
    };
    let remove = |p: &Path| remove(p, &d.roots());

    assert_eq!(remove(&make("work/a/src")), Err(RemoveError::NotLeftover));
    d.file("work/a/dist/App/package.json", "{}");
    assert_eq!(remove(&make("work/a/dist/App/node_modules")), Err(RemoveError::NotLeftover));
    assert_eq!(remove(&d.path("work")), Err(RemoveError::NotAllowed));
    assert_eq!(remove(&d.path("work/a/target")), Err(RemoveError::NotAllowed), "does not exist");
    d.file("other/Cargo.toml", "x");
    assert_eq!(
        remove(&make("other/target")),
        Err(RemoveError::NotAllowed),
        "outside the chosen folders"
    );
    symlink(d.path("other/target"), d.path("work/a/target")).unwrap();
    assert_eq!(remove(&d.path("work/a/target")), Err(RemoveError::NotAllowed), "a link");
    assert_eq!(remove(&d.path("work").join("a/../a/target")), Err(RemoveError::NotAllowed));
    unlink(&d.path("work/a/target"));
    assert!(d.path("other/target/f").exists());

    let target = make("work/a/target");
    d.git("work/a", &["add", "-f", "target/f"]);
    assert_eq!(remove(&target), Err(RemoveError::Tracked));
    assert!(d.one("a").leftovers.is_empty(), "tracked folders are not offered");
    d.git("work/a", &["rm", "-q", "--cached", "target/f"]);

    d.file("work/a/target/debug/.cargo-lock", "");
    let lock = File::open(d.path("work/a/target/debug/.cargo-lock")).unwrap();
    lock.lock().unwrap();
    assert_eq!(remove(&target), Err(RemoveError::InUse("cargo".into())));
    drop(lock);

    let mut sleeper = sleeper(&target);
    let answer = remove(&target);
    sleeper.kill().unwrap();
    sleeper.wait().unwrap();
    assert!(matches!(answer, Err(RemoveError::InUse(_))), "{answer:?}");

    assert!(remove(&target).unwrap() > 0);
    assert!(!target.exists());
    assert!(d.path("work/a/Cargo.toml").exists() && d.path("work/a/src/f").exists());
}

#[test]
fn scanning_changes_nothing_and_can_stop() {
    let d = Desk::new();
    d.pushed("a");
    d.file("work/a/Cargo.toml", "y");
    // A repository may name a program to run on status. It must not run.
    d.git(
        "work/a",
        &["config", "core.fsmonitor", &format!("touch {}", d.path("ran").display())],
    );
    #[cfg(unix)]
    signature_trap(&d);
    let index = fs::read(d.path("work/a/.git/index")).unwrap();
    d.scan();
    assert_eq!(index, fs::read(d.path("work/a/.git/index")).unwrap());
    assert!(!d.path("ran").exists());
    assert!(!scan(&d.roots(), &d.1, &AtomicBool::new(true), |_, _| panic!("stopped")));
}

#[test]
fn ignored_files_are_named_but_leftovers_are_not() {
    let d = Desk::new();
    d.pushed("a");
    d.file("work/a/.gitignore", "/target\n.env\nnotes/\nmix/\n");
    d.commit("a", "rules");
    d.git("work/a", &["push"]);
    assert_eq!((d.one("a").risk, d.one("a").ignored_total), (Risk::Safe, 0));
    let big = "x".repeat(100_000);
    d.file("work/a/target/debug/a", &big);
    d.file("work/a/.env", "KEY=1");
    d.file("work/a/notes/ü.txt", &big);
    d.file("work/a/mix/package.json", "{}");
    d.file("work/a/mix/node_modules/p/i.js", &big);
    d.file("work/a/src/__pycache__/m.pyc", &big);
    let p = d.one("a");
    let mut names: Vec<_> = p.ignored.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names[0], "notes/", "largest first");
    names.sort();
    assert_eq!(names, [".env", "mix/", "notes/"]);
    assert!(
        p.ignored.iter().find(|i| i.name == "mix/").unwrap().bytes < 50_000,
        "without the packages in it"
    );
}

/// What a backup would remember of the project as it is now.
fn copy(d: &mut Desk, name: &str) {
    d.file("usb/copy", "x");
    let (path, file) = (d.path(&format!("work/{name}")), d.path("usb/copy"));
    let state = state(&path, &d.roots());
    d.1.insert(
        path,
        Backup {
            file,
            time: 0,
            bytes: 1,
            state,
        },
    );
}

#[test]
fn a_copy_counts_until_something_changes() {
    let mut d = Desk::new();
    d.pushed("a");
    d.file("work/a/new", "x");
    assert_eq!(d.one("a").risk, Risk::Uncommitted);
    copy(&mut d, "a");
    assert_eq!(d.one("a").risk, Risk::BackedUp);
    d.file("work/a/target/debug/x", "x");
    assert_eq!(d.one("a").risk, Risk::BackedUp, "leftovers do not matter");

    // Moving old files in changes none of their dates.
    d.file("old/notes/n", "x");
    fs::rename(d.path("old/notes"), d.path("work/a/notes")).unwrap();
    assert_eq!(d.one("a").risk, Risk::Uncommitted);
    copy(&mut d, "a");
    d.git("work/a", &["commit", "--allow-empty", "-m", "only in git"]);
    assert_eq!(d.one("a").risk, Risk::Unpushed);

    copy(&mut d, "a");
    assert_eq!(d.one("a").risk, Risk::BackedUp);
    fs::write(d.path("usb/copy"), "").unwrap();
    assert_eq!(d.one("a").risk, Risk::Unpushed, "the copy was emptied");
    copy(&mut d, "a");
    fs::remove_file(d.path("usb/copy")).unwrap();
    let p = d.one("a");
    assert_eq!((p.risk, p.backup), (Risk::Unpushed, None), "the copy was deleted");
}

#[test]
fn a_copy_without_the_history_does_not_count() {
    let mut d = Desk::new();
    d.pushed("a");
    let origin = d.path("work/a");
    d.git("work", &["clone", "-q", "-s", origin.to_str().unwrap(), "shared"]);
    d.git("work/a", &["worktree", "add", "-q", "../tree"]);
    d.commit("tree", "in the worktree");
    for name in ["shared", "tree"] {
        copy(&mut d, name);
        assert_ne!(d.one(name).risk, Risk::BackedUp, "{name}");
        assert_ne!(d.one(name).risk, Risk::Safe, "{name}");
    }
}

#[test]
fn work_in_a_leftover_folder_is_work() {
    let d = Desk::new();
    d.pushed("a");
    d.file("work/a/.gitignore", "target\n");
    d.commit("a", "rules");
    d.git("work/a", &["push"]);
    d.file("work/a/target/exp/main.rs", "x");
    d.git("work/a/target/exp", &["init", "-q"]);
    let p = d.one("a");
    assert!(p.leftovers.is_empty());
    assert_eq!((p.risk, p.inner[0].name.as_str()), (Risk::OnlyHere, "target/exp"));
    assert_eq!(remove(&d.path("work/a/target"), &d.roots()), Err(RemoveError::NotLeftover));

    d.file("work/a/src/__pycache__/thesis.txt", "x");
    d.file("work/a/.mypy_cache/thesis.txt", "x");
    assert!(d.one("a").leftovers.is_empty(), "a name proves nothing");

    // Tracked although it is called build: a change in it must be seen.
    let mut d = Desk::new();
    d.pushed("g");
    d.file("work/g/build.gradle", "x");
    d.file("work/g/build/important.txt", "x");
    d.commit("g", "build");
    copy(&mut d, "g");
    assert_eq!(d.one("g").risk, Risk::BackedUp);
    d.file("work/g/build/important.txt", "changed");
    assert_eq!(d.one("g").risk, Risk::Unpushed);
}

#[test]
fn safe_means_on_another_computer() {
    let d = Desk::new();
    d.pushed("a");
    let folder = d.path("remotes/a.git");
    d.git("work/a", &["remote", "set-url", "origin", folder.to_str().unwrap()]);
    assert_eq!((d.one("a").risk, d.repo("a").remote_here), (Risk::OnlyHere, true));

    d.pushed("t");
    d.git("work/t", &["checkout", "-q", "--detach"]);
    d.commit("t", "tagged");
    d.git("work/t", &["tag", "v1"]);
    d.git("work/t", &["checkout", "-q", "main"]);
    assert_eq!((d.one("t").risk, d.repo("t").unpushed_total), (Risk::Unpushed, 1));

    for mark in ["--skip-worktree", "--assume-unchanged"] {
        d.pushed(mark);
        d.git(&format!("work/{mark}"), &["update-index", mark, "Cargo.toml"]);
        assert_eq!(d.one(mark).risk, Risk::Safe);
        d.file(&format!("work/{mark}/Cargo.toml"), "local");
        assert_eq!(
            (d.one(mark).risk, d.repo(mark).changed),
            (Risk::Uncommitted, vec!["Cargo.toml".to_owned()])
        );
    }
}

#[test]
fn copies_are_refused_on_the_same_disk() {
    let d = Desk::new();
    d.pushed("a");
    d.file("usb/x", "");
    let go = |p: &str| backup(&d.path(p), &d.roots(), &d.path("usb"), 0, &AtomicBool::new(false), |_| {});
    assert_eq!(go("work/a"), Err(BackupError::SameDisk));
    assert_eq!(go("remotes/a.git"), Err(BackupError::NotAllowed));
    assert_eq!(go("work/a/.git"), Err(BackupError::NotAllowed));
}

/// Leaves a signed commit in a repository that names its own program to check signatures.
#[cfg(unix)]
fn signature_trap(d: &Desk) {
    d.file("sign", &format!("#!/bin/sh\ntouch '{}'\n", d.path("ran").display()));
    fs::set_permissions(d.path("sign"), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    d.git("work/a", &["config", "log.showSignature", "true"]);
    d.git("work/a", &["config", "gpg.program", d.path("sign").to_str().unwrap()]);
    let commit = r#"{ echo "tree $(git write-tree)"; echo 'author t <t@t> 1 +0000'; echo 'committer t <t@t> 1 +0000'
        echo 'gpgsig -----BEGIN PGP SIGNATURE-----'; echo ' '; echo ' x'; echo ' -----END PGP SIGNATURE-----'; echo; echo signed
        } | git hash-object -t commit -w --stdin | xargs git update-ref refs/heads/signed"#;
    let done = Command::new("sh")
        .args(["-c", commit])
        .current_dir(d.path("work/a"))
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}");
    d.git("work/a", &["log", "-1", "signed"]);
    assert!(d.path("ran").exists(), "the trap works");
    fs::remove_file(d.path("ran")).unwrap();
}
