//! Finds the projects on this computer, says what would be lost with the disk, and removes build leftovers.
//! Never uses the network and never changes a repository.

mod find;
mod git;
mod leftovers;
mod model;
mod open;
mod platform;
mod scan;

pub use leftovers::{RemoveError, remove};
pub use model::*;
pub use open::{Place, open};
pub use platform::real;
pub use scan::scan;
