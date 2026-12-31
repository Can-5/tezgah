//! Copies one project to another disk. Usage: cargo run --release -p tezgah-core --example copy <projects> <project> <target>

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

fn main() {
    let a: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    let [root, project, target] = a.as_slice() else {
        panic!("three folders are needed")
    };
    println!(
        "{:?}",
        tezgah_core::backup(project, std::slice::from_ref(root), target, 0, &AtomicBool::new(false), |_| {})
    );
}
