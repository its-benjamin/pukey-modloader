use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::domain::classifier::classify_mod_files;
use crate::domain::planner::{build_deployment_plan, sanitize_folder_name};
use crate::domain::{DeploymentConflict, GameProfile, ModEntry, TargetRoot};

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Game installation not found. Pass --game-dir <path>.")]
    GameNotFound,
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("State serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ManagerState {
    pub profile: Option<GameProfile>,
    pub mods: Vec<ModEntry>,
    pub deployed_files: Vec<String>,
    pub modified_ini_files: Vec<String>,
    #[serde(default)]
    pub game_exe_fingerprint: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DeployResult {
    pub deployed_count: usize,
    pub ini_updated_count: usize,
    pub ue4ss_enabled: Vec<String>,
    pub conflicts: Vec<DeploymentConflict>,
    pub warnings: Vec<String>,
    pub dry_run: bool,
    pub planned_targets: Vec<String>,
}

pub trait FileSystem {
    fn exists(&self, path: &Path) -> bool;
    fn ensure_dir(&self, path: &Path) -> Result<(), AppError>;
    fn list_subdirs(&self, root: &Path) -> Result<Vec<std::path::PathBuf>, AppError>;
    fn list_files_relative(&self, root: &Path) -> Result<Vec<String>, AppError>;
    fn deploy_file(&self, src: &Path, dst: &Path) -> Result<(), AppError>;
    fn remove_file(&self, path: &Path) -> Result<(), AppError>;
    fn write_text(&self, path: &Path, content: &str) -> Result<(), AppError>;
    fn read_text(&self, path: &Path) -> Result<String, AppError>;
    fn prune_empty_dirs(&self, start: &Path, stop_at: &Path) -> Result<(), AppError>;
}

pub trait StateStore {
    fn load(&self) -> Result<ManagerState, AppError>;
    fn save(&self, state: &ManagerState) -> Result<(), AppError>;
}

pub trait GameDetector {
    fn detect(&self, override_dir: Option<&Path>) -> Option<GameProfile>;
    fn exe_fingerprint(&self, profile: &GameProfile) -> Option<String>;
}

pub trait IniMerger {
    fn apply_fragments(
        &self,
        ini_path: &Path,
        fragments: &BTreeMap<String, String>,
    ) -> Result<(), AppError>;
    fn rollback(&self, ini_path: &Path) -> Result<(), AppError>;
}

pub struct ModHandlerService<F, S, D, I> {
    fs: F,
    store: S,
    detector: D,
    ini_merger: I,
}

impl<F, S, D, I> ModHandlerService<F, S, D, I>
where
    F: FileSystem,
    S: StateStore,
    D: GameDetector,
    I: IniMerger,
{
    pub fn new(fs: F, store: S, detector: D, ini_merger: I) -> Self {
        Self {
            fs,
            store,
            detector,
            ini_merger,
        }
    }

    pub fn get_state(&self) -> Result<ManagerState, AppError> {
        self.store.load()
    }

    pub fn check_game_updated(&self) -> Result<Option<(String, String)>, AppError> {
        let state = self.store.load()?;
        let Some(profile) = &state.profile else {
            return Ok(None);
        };
        let Some(saved) = &state.game_exe_fingerprint else {
            return Ok(None);
        };
        if let Some(current) = self.detector.exe_fingerprint(profile) {
            if &current != saved {
                return Ok(Some((saved.clone(), current)));
            }
        }
        Ok(None)
    }

    pub fn detect_game(&self, override_dir: Option<&Path>) -> Result<GameProfile, AppError> {
        let profile = self.detector.detect(override_dir).ok_or(AppError::GameNotFound)?;
        let mut state = self.store.load()?;
        state.profile = Some(profile.clone());
        self.store.save(&state)?;
        Ok(profile)
    }

    fn require_profile(&self, state: &mut ManagerState) -> Result<GameProfile, AppError> {
        if let Some(p) = &state.profile {
            return Ok(p.clone());
        }
        let detected = self.detector.detect(None).ok_or(AppError::GameNotFound)?;
        state.profile = Some(detected.clone());
        Ok(detected)
    }

    pub fn purge(&self) -> Result<usize, AppError> {
        let mut state = self.store.load()?;
        let install_dir = state
            .profile
            .as_ref()
            .map(|p| std::path::PathBuf::from(&p.install_dir));
        let mut removed = 0usize;

        for deployed in &state.deployed_files {
            let p = Path::new(deployed);
            if self.fs.exists(p) {
                self.fs.remove_file(p)?;
                removed += 1;
            }
            if let (Some(parent), Some(stop)) = (p.parent(), install_dir.as_deref()) {
                self.fs.prune_empty_dirs(parent, stop)?;
            }
        }

        for ini in &state.modified_ini_files {
            let p = Path::new(ini);
            if self.fs.exists(p) {
                self.ini_merger.rollback(p)?;
            }
        }

        state.deployed_files.clear();
        state.modified_ini_files.clear();
        self.store.save(&state)?;
        Ok(removed)
    }

    pub fn sync_folder(&self, mods_dir: &Path, dry_run: bool) -> Result<DeployResult, AppError> {
        let mut state = self.store.load()?;
        let profile = self.require_profile(&mut state)?;
        self.fs.ensure_dir(mods_dir)?;

        let mut subdirs = self.fs.list_subdirs(mods_dir)?;
        subdirs.sort_by(|a, b| {
            a.file_name()
                .unwrap_or_default()
                .to_ascii_lowercase()
                .cmp(&b.file_name().unwrap_or_default().to_ascii_lowercase())
        });

        let mut discovered = Vec::new();
        let mut warnings = Vec::new();
        let current_fp = self.detector.exe_fingerprint(&profile);
        if let (Some(saved_fp), Some(cur_fp)) = (&state.game_exe_fingerprint, &current_fp) {
            if saved_fp != cur_fp {
                warnings.push(
                    "GAME UPDATE DETECTED: Game executable changed since last sync. If the game crashes, run 'pukey-mm purge' or update UE4SS/UE4SS_Signatures."
                        .to_string(),
                );
            }
        }

        for (order, folder) in subdirs.into_iter().enumerate() {
            let raw_name = folder
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("mod")
                .to_string();
            let enabled = !(raw_name.starts_with('_') || raw_name.starts_with('.'));
            let clean_name = raw_name.trim_start_matches(['_', '.']);
            let clean_name = if clean_name.is_empty() {
                raw_name.clone()
            } else {
                clean_name.to_string()
            };

            let files = self.fs.list_files_relative(&folder)?;
            let classification = classify_mod_files(&files);
            for w in classification.warnings {
                warnings.push(format!("[{raw_name}] {w}"));
            }

            discovered.push(ModEntry {
                id: sanitize_folder_name(&clean_name).to_ascii_lowercase(),
                name: clean_name,
                mod_type: classification.mod_type,
                source_dir: folder.to_string_lossy().to_string(),
                enabled,
                load_order: order,
                files,
            });
        }

        let plan = build_deployment_plan(&profile, &discovered);
        warnings.extend(plan.warnings.clone());

        if dry_run {
            let mut planned = Vec::new();
            let mut ini_targets = BTreeSet::new();
            for a in &plan.actions {
                if a.is_ini_fragment {
                    ini_targets.insert(a.target_rel_path.clone());
                    planned.push(format!("[INI] {}", a.target_rel_path));
                } else {
                    planned.push(a.target_rel_path.clone());
                }
            }
            return Ok(DeployResult {
                deployed_count: planned.len(),
                ini_updated_count: ini_targets.len(),
                ue4ss_enabled: plan.ue4ss_enabled_mods,
                conflicts: plan.conflicts,
                warnings,
                dry_run: true,
                planned_targets: planned,
            });
        }

        // Prune previous deployment before applying new plan
        self.purge()?;

        let mods_by_id: BTreeMap<String, &ModEntry> =
            discovered.iter().map(|m| (m.id.clone(), m)).collect();
        let mut deployed_paths: BTreeSet<String> = BTreeSet::new();
        let mut ini_fragments: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();

        for action in &plan.actions {
            let m = mods_by_id[&action.mod_id];
            let src_abs = Path::new(&m.source_dir).join(&action.source_rel_path);

            if action.is_ini_fragment {
                let ini_abs = Path::new(&profile.appdata_config_dir)
                    .join(&action.target_rel_path)
                    .to_string_lossy()
                    .to_string();
                let content = self.fs.read_text(&src_abs)?;
                ini_fragments
                    .entry(ini_abs)
                    .or_default()
                    .insert(m.id.clone(), content);
                continue;
            }

            let root = match action.target_root {
                TargetRoot::Install => Path::new(&profile.install_dir),
                TargetRoot::AppData => Path::new(&profile.appdata_config_dir),
            };
            let dst_abs = root.join(&action.target_rel_path);
            self.fs.deploy_file(&src_abs, &dst_abs)?;
            deployed_paths.insert(dst_abs.to_string_lossy().to_string());
        }

        for mod_folder in &plan.ue4ss_enabled_mods {
            let enabled_txt = Path::new(&profile.install_dir)
                .join(&profile.project_name)
                .join("Binaries")
                .join("Win64")
                .join("ue4ss")
                .join("Mods")
                .join(mod_folder)
                .join("enabled.txt");
            self.fs.write_text(&enabled_txt, "")?;
            deployed_paths.insert(enabled_txt.to_string_lossy().to_string());
        }

        let mut modified_inis = Vec::new();
        for (ini_path, fragments) in &ini_fragments {
            self.ini_merger.apply_fragments(Path::new(ini_path), fragments)?;
            modified_inis.push(ini_path.clone());
        }

        state.profile = Some(profile);
        state.mods = discovered;
        state.deployed_files = deployed_paths.into_iter().collect();
        state.modified_ini_files = modified_inis;
        state.game_exe_fingerprint = current_fp;
        self.store.save(&state)?;

        Ok(DeployResult {
            deployed_count: state.deployed_files.len(),
            ini_updated_count: state.modified_ini_files.len(),
            ue4ss_enabled: plan.ue4ss_enabled_mods,
            conflicts: plan.conflicts,
            warnings,
            dry_run: false,
            planned_targets: vec![],
        })
    }
}
