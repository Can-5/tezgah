//! Lists every leftover and shared cache. Usage: cargo run --release -p tezgah-core --example leftovers <folder>...

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

fn main() {
    let roots: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    let all = Mutex::new(Vec::new());
    tezgah_core::scan(&roots, &Default::default(), &AtomicBool::new(false), |p, _| {
        all.lock().unwrap().extend(p.leftovers.into_iter().map(|l| (l.bytes, l.path)));
    });
    let mut all = all.into_inner().unwrap();
    all.sort_by_key(|(bytes, _)| std::cmp::Reverse(*bytes));
    for (bytes, path) in &all {
        println!("{:>7} MB  {}", bytes >> 20, path.display());
    }
    if let Some(home) = std::env::home_dir() {
        for c in tezgah_core::shared_caches(&home) {
            println!("{:>7} MB  {} ({})", c.bytes >> 20, c.path.display(), c.tool);
        }
    }
}
