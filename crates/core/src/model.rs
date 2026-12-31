use std::path::PathBuf;

use serde::Serialize;

use crate::backup::Backup;

#[derive(Debug, Clone, Serialize)]
pub struct Project {
    pub path: PathBuf,
    pub name: String,
    pub risk: Risk,
    pub git: Git,
    /// Everything but the leftovers, with the git history.
    pub work_bytes: u64,
    pub files: u64,
    pub leftovers: Vec<Leftover>,
    /// The disk compresses files, so less space comes free than the sizes say.
    pub compressed: bool,
    /// What git ignores and is no leftover. It is on no remote either.
    pub ignored: Vec<Ignored>,
    pub ignored_total: usize,
    pub ignored_bytes: u64,
    /// Repositories inside the project, such as submodules, that hold work of their own.
    pub inner: Vec<Inner>,
    /// The newest copy that Tezgâh made on another disk and that is not known to be gone.
    pub backup: Option<Backup>,
    /// Unix seconds of the last commit or file change.
    pub last_activity: i64,
    /// Files that look like passwords or keys and would end up in a commit, or already have.
    pub secrets: Vec<String>,
    /// Folders that could not be read, so sizes may be too small.
    pub unreadable: u64,
}

/// What happens to the work when this disk is gone. Ordered from worst to best.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Risk {
    /// No copy anywhere else is known.
    OnlyHere,
    /// Commits exist that no remote has.
    Unpushed,
    /// Only changes outside any commit.
    Uncommitted,
    /// Git refused to answer.
    Unknown,
    /// One of the above, but nothing changed since the copy on another disk.
    BackedUp,
    Safe,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Git {
    None,
    Failed { message: String },
    Repo(Box<Repo>),
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Repo {
    /// The project lies in a larger repository, which tracks it.
    pub inside: Option<PathBuf>,
    /// None on a detached head.
    pub branch: Option<String>,
    /// Address without user name or token.
    pub remote: Option<String>,
    /// Every remote is a folder on the disk of the project, so none is a copy.
    pub remote_here: bool,
    pub commits: bool,
    pub unpushed: Vec<Commit>,
    pub unpushed_total: usize,
    pub changed: Vec<String>,
    pub changed_total: usize,
    /// Files and folders git does not know yet.
    pub untracked: Vec<String>,
    pub untracked_total: usize,
    pub stashes: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Commit {
    pub id: String,
    pub subject: String,
    pub time: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Inner {
    /// Path inside the project.
    pub name: String,
    pub risk: Risk,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Ignored {
    /// Path inside the project. Ends with / for a folder.
    pub name: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Leftover {
    pub path: PathBuf,
    /// Path inside the project.
    pub name: String,
    pub kind: LeftoverKind,
    /// Space that comes free when it is removed, before compression.
    pub bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LeftoverKind {
    /// Made again by the next build.
    Build,
    /// Downloaded again by the package manager.
    Packages,
    /// Fills itself again.
    Cache,
}
