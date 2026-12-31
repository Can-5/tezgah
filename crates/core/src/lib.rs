//! Finds the projects on this computer, says what would be lost with the disk, and removes build leftovers.
//! Copies projects to another disk. Never uses the network and never changes a repository.

mod backup;
mod caches;
mod find;
mod git;
mod leftovers;
mod model;
mod open;
mod platform;
mod scan;

pub use backup::{Backup, BackupError, Saved, backup};
pub use caches::{SharedCache, remove_shared, shared_caches};
pub use leftovers::{RemoveError, remove};
pub use model::*;
pub use open::{Place, open};
pub use platform::{free, real};
pub use scan::{scan, state};
