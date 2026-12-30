use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Files,
    Terminal,
}

/// Shows a folder in the file manager or a terminal.
pub fn open(dir: &Path, place: Place) -> io::Result<()> {
    let start = |program: &str, args: &[&str]| {
        let mut c = Command::new(program);
        c.args(args)
            .current_dir(dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut child = c.spawn()?;
        // Collects the exit code, or a finished program would stay in the process list.
        std::thread::spawn(move || child.wait());
        Ok(())
    };
    match place {
        #[cfg(target_os = "macos")]
        Place::Files => start("open", &["."]),
        #[cfg(target_os = "macos")]
        Place::Terminal => start("open", &["-a", "Terminal", "."]),
        #[cfg(windows)]
        Place::Files => start("explorer", &["."]),
        // The suggested commands are written for Git Bash, which comes with git.
        #[cfg(windows)]
        Place::Terminal => match crate::git::home() {
            Some(git) => start(&git.join("git-bash.exe").to_string_lossy(), &[]),
            None => start("cmd", &["/c", "start", "cmd"]),
        },
        #[cfg(not(any(target_os = "macos", windows)))]
        Place::Files => start("xdg-open", &["."]),
        #[cfg(not(any(target_os = "macos", windows)))]
        Place::Terminal => {
            // All of these start in the folder they are called from.
            let names = [
                "xdg-terminal-exec",
                "konsole",
                "ptyxis",
                "kgx",
                "gnome-terminal",
                "ghostty",
                "kitty",
                "alacritty",
                "foot",
                "xfce4-terminal",
                "xterm",
            ];
            for n in names {
                match start(n, &[]) {
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                    other => return other,
                }
            }
            Err(io::Error::new(io::ErrorKind::NotFound, "no terminal found"))
        }
    }
}
