//! The trainer's files on this computer, in the user's configuration folder, so a rebuild never
//! loses them: `trainer.cfg`, and `course/` for lessons of the player's own.

use std::path::{Path, PathBuf};

use lurch_trainer::ports::{CourseFiles, Store};

/// `$XDG_CONFIG_HOME/lurch`, or under `~/.config`.
pub fn folder() -> Option<PathBuf> {
    let dir = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(dir.join("lurch"))
}

pub struct File(pub PathBuf);

impl Store for File {
    fn load(&self) -> Option<String> {
        std::fs::read_to_string(&self.0).ok()
    }

    fn save(&self, text: &str) -> Result<(), String> {
        let dir = self.0.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&self.0, text)).map_err(|e| format!("{}: {e}", self.0.display()))
    }
}

/// A folder laid out as the built-in course is.
pub struct Folder(pub PathBuf);

impl CourseFiles for Folder {
    fn files(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for sub in ["chains", "lessons", "yards"] {
            for f in std::fs::read_dir(self.0.join(sub)).into_iter().flatten().flatten() {
                if let (Ok(name), Ok(text)) = (f.file_name().into_string(), std::fs::read_to_string(f.path())) {
                    out.push((format!("{sub}/{name}"), text));
                }
            }
        }
        out
    }
}
