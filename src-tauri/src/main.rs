// No console behind the window on Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod settings;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};

use serde::Serialize;
use settings::{Language, Settings};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tezgah_core::{BackupError, Place, Project, RemoveError, Saved, SharedCache};

struct Desk {
    file: PathBuf,
    settings: Mutex<Settings>,
    /// Stops the scan that runs now.
    stop: Mutex<Arc<AtomicBool>>,
    /// Stops the copy that is being made.
    stop_backup: Mutex<Arc<AtomicBool>>,
}

impl Desk {
    fn settings(&self) -> MutexGuard<'_, Settings> {
        self.settings.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Stops what ran before and gives the switch for what runs next.
    fn restart(switch: &Mutex<Arc<AtomicBool>>) -> Arc<AtomicBool> {
        let new = Arc::new(AtomicBool::new(false));
        std::mem::replace(&mut *switch.lock().unwrap_or_else(|e| e.into_inner()), new.clone()).store(true, Relaxed);
        new
    }

    fn change(&self, f: impl FnOnce(&mut Settings)) -> Result<Settings, String> {
        let mut now = self.settings();
        let mut new = now.clone();
        f(&mut new);
        new.save(&self.file).map_err(|e| e.to_string())?;
        *now = new.clone();
        Ok(new)
    }
}

#[derive(Serialize)]
struct Initial {
    settings: Settings,
    home: PathBuf,
    /// Folders where projects are often kept, if they exist.
    suggestions: Vec<PathBuf>,
    version: &'static str,
    /// "linux", "macos" or "windows".
    system: &'static str,
}

#[tauri::command]
fn initial(app: AppHandle, desk: State<'_, Desk>) -> Result<Initial, String> {
    let home = app.path().home_dir().map_err(|e| e.to_string())?;
    let mut suggestions: Vec<PathBuf> = [
        "Projects",
        "projects",
        "Projeler",
        "Code",
        "code",
        "src",
        "dev",
        "git",
        "repos",
        "workspace",
        "Developer",
        "source/repos",
    ]
    .iter()
    .map(|n| home.join(n))
    .collect();
    suggestions.extend(app.path().document_dir());
    suggestions.retain(|p| p.is_dir());
    Ok(Initial {
        settings: desk.settings().clone(),
        home,
        suggestions,
        version: env!("CARGO_PKG_VERSION"),
        system: std::env::consts::OS,
    })
}

#[derive(Clone, Serialize)]
struct Found {
    scan: u32,
    total: usize,
    project: Project,
}

/// Sends a `found` event for every project. Returns whether it ran to the end.
#[tauri::command]
async fn scan(app: AppHandle, desk: State<'_, Desk>, scan: u32) -> Result<bool, String> {
    let stop = Desk::restart(&desk.stop);
    let Settings { roots, backups, .. } = desk.settings().clone();
    let work = move || {
        tezgah_core::scan(&roots, &backups, &stop, |project, total| {
            let _ = app.emit("found", Found { scan, total, project });
        })
    };
    tauri::async_runtime::spawn_blocking(work).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn add_root(app: AppHandle, desk: State<'_, Desk>, title: String) -> Result<Option<Settings>, String> {
    let ask = move || app.dialog().file().set_title(title).blocking_pick_folder();
    let picked = tauri::async_runtime::spawn_blocking(ask).await.map_err(|e| e.to_string())?;
    let Some(folder) = picked.and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    use_root(desk, folder).map(Some)
}

#[tauri::command]
fn use_root(desk: State<'_, Desk>, folder: PathBuf) -> Result<Settings, String> {
    // Without links, so that paths from a scan compare equal to real ones.
    let folder = tezgah_core::real(&folder).map_err(|e| e.to_string())?;
    desk.change(|s| {
        // A folder inside another one would be scanned twice.
        if !s.roots.iter().any(|r| folder.starts_with(r)) {
            s.roots.retain(|r| !r.starts_with(&folder));
            s.roots.push(folder);
        }
    })
}

#[tauri::command]
fn drop_root(desk: State<'_, Desk>, folder: PathBuf) -> Result<Settings, String> {
    desk.change(|s| s.roots.retain(|r| *r != folder))
}

#[tauri::command]
fn set_hidden(desk: State<'_, Desk>, project: PathBuf, hidden: bool) -> Result<Settings, String> {
    desk.change(|s| {
        s.hidden.retain(|p| *p != project);
        if hidden {
            s.hidden.push(project);
        }
    })
}

#[tauri::command]
fn set_language(desk: State<'_, Desk>, language: Language) -> Result<Settings, String> {
    desk.change(|s| s.language = language)
}

#[tauri::command]
async fn remove(desk: State<'_, Desk>, path: PathBuf) -> Result<u64, RemoveError> {
    let roots = desk.settings().roots.clone();
    let work = move || tezgah_core::remove(&path, &roots);
    tauri::async_runtime::spawn_blocking(work)
        .await
        .unwrap_or_else(|e| Err(RemoveError::Failed(e.to_string())))
}

#[tauri::command]
async fn shared_caches(app: AppHandle) -> Result<Vec<SharedCache>, String> {
    let home = app.path().home_dir().map_err(|e| e.to_string())?;
    let work = move || tezgah_core::shared_caches(&home);
    tauri::async_runtime::spawn_blocking(work).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn remove_shared(app: AppHandle, tool: String) -> Result<u64, RemoveError> {
    let home = app.path().home_dir().map_err(|e| RemoveError::Failed(e.to_string()))?;
    let work = move || tezgah_core::remove_shared(&home, &tool);
    tauri::async_runtime::spawn_blocking(work)
        .await
        .unwrap_or_else(|e| Err(RemoveError::Failed(e.to_string())))
}

/// Free bytes where the projects and the shared caches are.
#[tauri::command]
async fn free_space(app: AppHandle, desk: State<'_, Desk>) -> Result<Option<u64>, ()> {
    let mut folders = desk.settings().roots.clone();
    // A folder on a drive that is not plugged in has nothing to free.
    folders.retain(|f| f.is_dir());
    folders.extend(app.path().home_dir());
    let work = move || tezgah_core::free(&folders);
    Ok(tauri::async_runtime::spawn_blocking(work).await.ok().flatten())
}

#[tauri::command]
async fn choose_backup_folder(app: AppHandle, desk: State<'_, Desk>, title: String) -> Result<Option<Settings>, String> {
    let ask = move || app.dialog().file().set_title(title).blocking_pick_folder();
    let picked = tauri::async_runtime::spawn_blocking(ask).await.map_err(|e| e.to_string())?;
    match picked.and_then(|p| p.into_path().ok()) {
        Some(folder) => desk.change(|s| s.backup_folder = Some(folder)).map(Some),
        None => Ok(None),
    }
}

/// Copies one project into the chosen folder. `offset` is the local time minus UTC in seconds. Sends `copied` events with the bytes read so far.
#[tauri::command]
async fn backup(app: AppHandle, desk: State<'_, Desk>, project: PathBuf, offset: i64) -> Result<Saved, BackupError> {
    let failed = |e: String| BackupError::Failed(e);
    let stop = Desk::restart(&desk.stop_backup);
    let Settings { roots, backup_folder, .. } = desk.settings().clone();
    let folder = backup_folder.ok_or(BackupError::NotAllowed)?;
    let path = project.clone();
    let work = move || {
        let mut told = std::time::Instant::now();
        tezgah_core::backup(&path, &roots, &folder, offset, &stop, |bytes| {
            if told.elapsed().as_millis() > 100 {
                told = std::time::Instant::now();
                let _ = app.emit("copied", bytes);
            }
        })
    };
    let saved = tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| failed(e.to_string()))??;
    let copy = saved.backup.clone();
    desk.change(|s| drop(s.backups.insert(project, copy))).map_err(failed)?;
    Ok(saved)
}

#[tauri::command]
fn stop_backup(desk: State<'_, Desk>) {
    Desk::restart(&desk.stop_backup);
}

#[tauri::command]
fn open(desk: State<'_, Desk>, path: PathBuf, place: Place) -> Result<(), String> {
    let known = |p: &Path| {
        p.is_dir()
            && desk
                .settings()
                .roots
                .iter()
                .any(|r| tezgah_core::real(p).is_ok_and(|p| p.starts_with(r)))
    };
    if !known(&path) {
        return Err("not a known folder".into());
    }
    tezgah_core::open(&path, place).map_err(|e| e.to_string())
}

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let file = app.path().app_config_dir()?.join("settings.json");
            app.manage(Desk {
                settings: Mutex::new(Settings::load(&file)),
                file,
                stop: Mutex::default(),
                stop_backup: Mutex::default(),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            initial,
            scan,
            add_root,
            use_root,
            drop_root,
            set_hidden,
            set_language,
            remove,
            shared_caches,
            remove_shared,
            free_space,
            choose_backup_folder,
            backup,
            stop_backup,
            open
        ])
        .run(tauri::generate_context!());
    if let Err(e) = app {
        eprintln!("tezgah: {e}");
        std::process::exit(1);
    }
}
