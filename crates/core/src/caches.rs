//! Download caches that all projects share. Each has a fixed place below the home folder.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::leftovers::{RemoveError, size};
use crate::platform;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SharedCache {
    /// Name of the tool, and all that the window may send back.
    pub tool: &'static str,
    pub path: PathBuf,
    pub bytes: u64,
}

struct Known {
    tool: &'static str,
    /// Below the cache folder, or below home when it starts with ~.
    at: &'static str,
    /// Only what this tool makes: one of these must be there.
    proof: &'static [&'static str],
    /// Programs that use it.
    users: &'static [&'static str],
}

const KNOWN: &[Known] = &[
    Known {
        tool: "cargo",
        at: "~.cargo/registry/src",
        proof: &["../CACHEDIR.TAG"],
        users: &["cargo", "rustc", "rust-analyzer"],
    },
    Known {
        tool: "cargo",
        at: "~.cargo/registry/cache",
        proof: &["../CACHEDIR.TAG"],
        users: &["cargo", "rustc", "rust-analyzer"],
    },
    Known {
        tool: "npm",
        at: "~.npm/_cacache",
        proof: &["content-v2"],
        users: &["npm", "npx"],
    },
    Known {
        tool: "pip",
        at: "pip",
        proof: &["http-v2", "http", "wheels"],
        users: &["pip", "pip3"],
    },
    Known {
        tool: "uv",
        at: "uv",
        proof: &["CACHEDIR.TAG"],
        users: &["uv", "uvx"],
    },
    Known {
        tool: "Go",
        at: "go-build",
        proof: &["trim.txt"],
        users: &["go", "gopls"],
    },
    Known {
        tool: "Gradle",
        at: "~.gradle/caches",
        proof: &["modules-2"],
        users: &["java"],
    },
    Known {
        tool: "Yarn",
        at: "yarn",
        proof: &["v6"],
        users: &["yarn", "yarnpkg"],
    },
];

impl Known {
    fn place(&self, home: &Path) -> Option<PathBuf> {
        let path = match self.at.strip_prefix('~') {
            Some(at) => home.join(at),
            None => home
                .join(if cfg!(target_os = "macos") { "Library/Caches" } else { ".cache" })
                .join(self.at),
        };
        let proven = || self.proof.iter().any(|p| path.join(p).exists());
        // A link could lead anywhere, and a moved cache is the user's own arrangement.
        (platform::real(&path).is_ok_and(|r| r == path && r.is_dir()) && proven()).then_some(path)
    }
}

/// The caches that exist, largest first.
pub fn shared_caches(home: &Path) -> Vec<SharedCache> {
    let Ok(home) = platform::real(home) else { return Vec::new() };
    let mut out: Vec<SharedCache> = Vec::new();
    for k in KNOWN {
        let Some(path) = k.place(&home) else { continue };
        let bytes = size(&path).0;
        match out.iter_mut().find(|c| c.tool == k.tool) {
            Some(c) => {
                c.bytes += bytes;
                c.path = path.parent().unwrap_or(&path).to_path_buf();
            }
            None => out.push(SharedCache { tool: k.tool, path, bytes }),
        }
    }
    out.retain(|c| c.bytes > 0);
    out.sort_by_key(|c| std::cmp::Reverse(c.bytes));
    out
}

/// Empties the cache of one tool and returns the freed bytes. The path comes from here, never from the window.
pub fn remove_shared(home: &Path, tool: &str) -> Result<u64, RemoveError> {
    let home = platform::real(home).map_err(|_| RemoveError::NotAllowed)?;
    let places: Vec<_> = KNOWN
        .iter()
        .filter(|k| k.tool == tool)
        .filter_map(|k| Some((k, k.place(&home)?)))
        .collect();
    if places.is_empty() {
        return Err(RemoveError::NotAllowed);
    }
    let programs = platform::programs().map_err(RemoveError::Failed)?;
    for (known, path) in &places {
        let uses = |p: &platform::Program| known.users.iter().any(|u| p.is(u)) || p.file.starts_with(path) || p.folder.starts_with(path);
        if let Some(p) = programs.iter().find(|p| uses(p)) {
            return Err(RemoveError::InUse(p.name.clone()));
        }
        if platform::disk(path) != path.parent().and_then(platform::disk) || platform::mounted_below(path) {
            return Err(RemoveError::NotAllowed);
        }
    }
    let mut freed = 0;
    for (_, path) in &places {
        let bytes = size(path).0;
        fs::remove_dir_all(path).map_err(|e| RemoveError::Failed(e.to_string()))?;
        freed += bytes;
    }
    Ok(freed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_proven_caches_in_their_place_go() {
        let t = tempfile::tempdir().unwrap();
        let home = platform::real(t.path()).unwrap();
        let cache = if cfg!(target_os = "macos") { "Library/Caches" } else { ".cache" };
        let make = |p: &str| {
            let p = home.join(p);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, "x".repeat(9000)).unwrap();
        };
        make(".npm/_cacache/content-v2/a");
        make(".npm/_logs/a");
        make(&format!("{cache}/uv/mine.txt"));
        make(&format!("{cache}/other/a"));
        let found = shared_caches(&home);
        assert_eq!(found.iter().map(|c| c.tool).collect::<Vec<_>>(), ["npm"], "uv has no proof");
        for wrong in ["uv", "other", "../..", ""] {
            assert_eq!(remove_shared(&home, wrong), Err(RemoveError::NotAllowed));
        }
        #[cfg(unix)]
        {
            make("elsewhere/http/a");
            std::os::unix::fs::symlink(home.join("elsewhere"), home.join(cache).join("pip")).unwrap();
            assert_eq!(remove_shared(&home, "pip"), Err(RemoveError::NotAllowed), "a link");
        }
        // A running npm on the computer of whoever tests would rightly stop this.
        match remove_shared(&home, "npm") {
            Ok(freed) => assert!(freed >= 9000 && !home.join(".npm/_cacache").exists()),
            Err(e) => assert!(matches!(e, RemoveError::InUse(_)), "{e:?}"),
        }
        assert!(home.join(".npm/_logs/a").exists() && home.join(cache).join("uv/mine.txt").exists());
    }
}
