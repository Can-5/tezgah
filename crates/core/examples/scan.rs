//! Prints what the window would show. Usage: cargo run --release -p tezgah-core --example scan <folder>...

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

fn main() {
    let roots: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    let all = Mutex::new(Vec::new());
    let begun = std::time::Instant::now();
    tezgah_core::scan(&roots, &Default::default(), &AtomicBool::new(false), |p, _| {
        all.lock().unwrap().push(p)
    });
    let time = begun.elapsed();
    let mut all = all.into_inner().unwrap();
    all.sort_by_key(|p| p.risk);
    for p in &all {
        let left: u64 = p.leftovers.iter().map(|l| l.bytes).sum();
        let git = match &p.git {
            tezgah_core::Git::Repo(r) => format!(
                "unpushed {} changed {} new {} stash {}{}",
                r.unpushed_total,
                r.changed_total,
                r.untracked_total,
                r.stashes,
                if r.inside.is_some() { " (inside)" } else { "" }
            ),
            tezgah_core::Git::None => "no git".into(),
            tezgah_core::Git::Failed { message } => format!("failed: {}", message.lines().next().unwrap_or("")),
        };
        println!(
            "{:<12} {:<22} {:>7} MB work {:>7} MB leftovers {:>5} MB ignored  {git}  {}",
            format!("{:?}", p.risk),
            p.name,
            p.work_bytes >> 20,
            left >> 20,
            p.ignored_bytes >> 20,
            p.secrets.join(" ")
        );
    }
    let left: u64 = all.iter().flat_map(|p| &p.leftovers).map(|l| l.bytes).sum();
    println!(
        "{} projects, {:.1} GB leftovers, {:.1} s",
        all.len(),
        left as f64 / 1e9,
        time.as_secs_f32()
    );
}
