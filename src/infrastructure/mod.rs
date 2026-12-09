use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::application::{AppError, FileSystem, GameDetector, IniMerger, ManagerState, StateStore};
use crate::domain::GameProfile;

pub const DEFAULT_PROJECT_NAME: &str = "PUKEY_GODDESS_SHOT_TRICK";

pub struct LocalFileSystem;

impl FileSystem for LocalFileSystem {
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn ensure_dir(&self, path: &Path) -> Result<(), AppError> {
        fs::create_dir_all(path)?;
        Ok(())
    }

    fn list_subdirs(&self, root: &Path) -> Result<Vec<PathBuf>, AppError> {
        let mut dirs = Vec::new();
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            }
        }
        Ok(dirs)
    }

    fn list_files_relative(&self, root: &Path) -> Result<Vec<String>, AppError> {
        let mut files = Vec::new();
        for entry in WalkDir::new(root).into_iter().filter_map(Result::ok) {
            if entry.file_type().is_file() {
                if let Ok(rel) = entry.path().strip_prefix(root) {
                    files.push(rel.to_string_lossy().replace('\\', "/"));
                }
            }
        }
        files.sort();
        Ok(files)
    }

    fn deploy_file(&self, src: &Path, dst: &Path) -> Result<(), AppError> {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        if dst.exists() {
            fs::remove_file(dst)?;
        }
        if fs::hard_link(src, dst).is_err() {
            fs::copy(src, dst)?;
        }
        Ok(())
    }

    fn remove_file(&self, path: &Path) -> Result<(), AppError> {
        if path.exists() {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    fn write_text(&self, path: &Path, content: &str) -> Result<(), AppError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, content)?;
        Ok(())
    }

    fn read_text(&self, path: &Path) -> Result<String, AppError> {
        Ok(fs::read_to_string(path)?)
    }

    fn prune_empty_dirs(&self, start: &Path, stop_at: &Path) -> Result<(), AppError> {
        let stop = stop_at.canonicalize().unwrap_or_else(|_| stop_at.to_path_buf());
        let mut current = start.canonicalize().unwrap_or_else(|_| start.to_path_buf());
        while current != stop && current.starts_with(&stop) {
            let is_empty = fs::read_dir(&current)
                .map(|mut it| it.next().is_none())
                .unwrap_or(false);
            if is_empty {
                let _ = fs::remove_dir(&current);
                if let Some(parent) = current.parent() {
                    current = parent.to_path_buf();
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        Ok(())
    }
}

pub struct JsonStateStore {
    path: PathBuf,
}

impl JsonStateStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl StateStore for JsonStateStore {
    fn load(&self) -> Result<ManagerState, AppError> {
        if !self.path.exists() {
            return Ok(ManagerState::default());
        }
        let raw = fs::read_to_string(&self.path)?;
        Ok(serde_json::from_str(&raw)?)
    }

    fn save(&self, state: &ManagerState) -> Result<(), AppError> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = self.path.with_extension("tmp");
        let json = serde_json::to_string_pretty(state)?;
        fs::write(&tmp, json)?;
        fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

pub struct PukeyGameDetector;

impl PukeyGameDetector {
    fn steam_library_roots() -> Vec<PathBuf> {
        let mut roots = vec![
            PathBuf::from(r"C:\Program Files (x86)\Steam"),
            PathBuf::from(r"D:\SteamLibrary"),
            PathBuf::from(r"C:\SteamLibrary"),
        ];

        // Parse Steam's libraryfolders.vdf to support any player's custom Steam library drives
        let vdf_path = Path::new(r"C:\Program Files (x86)\Steam\steamapps\libraryfolders.vdf");
        if let Ok(content) = fs::read_to_string(vdf_path) {
            for line in content.lines() {
                let trimmed = line.trim();
                if let Some(rest) = trimmed.strip_prefix("\"path\"") {
                    if let Some(start) = rest.find('"') {
                        let tail = &rest[start + 1..];
                        if let Some(end) = tail.find('"') {
                            let lib = tail[..end].replace("\\\\", "\\");
                            let pb = PathBuf::from(lib);
                            if !roots.contains(&pb) {
                                roots.push(pb);
                            }
                        }
                    }
                }
            }
        }
        roots
    }
}

impl GameDetector for PukeyGameDetector {
    fn detect(&self, override_dir: Option<&Path>) -> Option<GameProfile> {
        let install_dir = if let Some(dir) = override_dir {
            if dir.is_dir() {
                Some(dir.to_path_buf())
            } else {
                None
            }
        } else {
            Self::steam_library_roots()
                .into_iter()
                .map(|root| root.join("steamapps").join("common").join(DEFAULT_PROJECT_NAME))
                .find(|candidate| {
                    candidate
                        .join(DEFAULT_PROJECT_NAME)
                        .join("Content")
                        .join("Paks")
                        .is_dir()
                })
        }?;

        let local_appdata = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| {
            std::env::var("USERPROFILE")
                .map(|u| format!(r"{u}\AppData\Local"))
                .unwrap_or_else(|_| ".".to_string())
        });
        let appdata_config = PathBuf::from(local_appdata)
            .join(DEFAULT_PROJECT_NAME)
            .join("Saved")
            .join("Config")
            .join("Windows");

        Some(GameProfile {
            game_name: "PUKEY GODDESS SHOT TRICK".to_string(),
            install_dir: install_dir.to_string_lossy().to_string(),
            project_name: DEFAULT_PROJECT_NAME.to_string(),
            appdata_config_dir: appdata_config.to_string_lossy().to_string(),
        })
    }

    fn exe_fingerprint(&self, profile: &GameProfile) -> Option<String> {
        let exe = Path::new(&profile.install_dir)
            .join(&profile.project_name)
            .join("Binaries")
            .join("Win64")
            .join(format!("{}-Win64-Shipping.exe", profile.project_name));
        let meta = fs::metadata(exe).ok()?;
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Some(format!("size:{}:mtime:{}", meta.len(), mtime))
    }
}

const BEGIN_MARKER: &str = "; >>> PUKEY-MM MANAGED BEGIN >>>";
const END_MARKER: &str = "; <<< PUKEY-MM MANAGED END <<<";

pub struct ManagedIniMerger;

impl ManagedIniMerger {
    fn strip_managed(text: &str) -> String {
        let mut out = Vec::new();
        let mut inside = false;
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed == BEGIN_MARKER {
                inside = true;
                continue;
            }
            if trimmed == END_MARKER {
                inside = false;
                continue;
            }
            if !inside {
                out.push(line);
            }
        }
        let joined = out.join("\n").trim_end().to_string();
        if joined.is_empty() {
            String::new()
        } else {
            format!("{joined}\n")
        }
    }
}

impl IniMerger for ManagedIniMerger {
    fn apply_fragments(
        &self,
        ini_path: &Path,
        fragments: &BTreeMap<String, String>,
    ) -> Result<(), AppError> {
        if let Some(parent) = ini_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let existing = if ini_path.exists() {
            fs::read_to_string(ini_path)?
        } else {
            String::new()
        };
        let base = Self::strip_managed(&existing);

        if fragments.is_empty() {
            fs::write(ini_path, base)?;
            return Ok(());
        }

        let mut block = vec![BEGIN_MARKER.to_string()];
        for (mod_id, content) in fragments {
            block.push(format!("; -- mod: {mod_id}"));
            block.push(content.trim().to_string());
        }
        block.push(END_MARKER.to_string());

        let merged = if base.trim().is_empty() {
            format!("{}\n", block.join("\n"))
        } else {
            format!("{}\n\n{}\n", base.trim_end(), block.join("\n"))
        };
        fs::write(ini_path, merged)?;
        Ok(())
    }

    fn rollback(&self, ini_path: &Path) -> Result<(), AppError> {
        if !ini_path.exists() {
            return Ok(());
        }
        let existing = fs::read_to_string(ini_path)?;
        let cleaned = Self::strip_managed(&existing);
        fs::write(ini_path, cleaned)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ini_merger_preserves_user_settings_and_rolls_back() {
        let dir = std::env::temp_dir().join(format!("pukey_mm_ini_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let ini_path = dir.join("Engine.ini");
        fs::write(&ini_path, "[User]\nKeepMe=1\n").unwrap();

        let merger = ManagedIniMerger;
        let mut frags = BTreeMap::new();
        frags.insert("sharpen".into(), "[SystemSettings]\nr.Tonemapper.Sharpen=0.5".into());
        merger.apply_fragments(&ini_path, &frags).unwrap();

        let merged = fs::read_to_string(&ini_path).unwrap();
        assert!(merged.contains("KeepMe=1"));
        assert!(merged.contains("r.Tonemapper.Sharpen=0.5"));

        merger.rollback(&ini_path).unwrap();
        let rolled = fs::read_to_string(&ini_path).unwrap();
        assert!(rolled.contains("KeepMe=1"));
        assert!(!rolled.contains("r.Tonemapper.Sharpen=0.5"));

        let _ = fs::remove_dir_all(&dir);
    }
}
