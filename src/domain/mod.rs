pub mod classifier;
pub mod planner;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModType {
    PakIostore,
    LogicMod,
    Ue4ssLua,
    Ue4ssCpp,
    Ue4ssFramework,
    Ue4ssSignatures,
    IniTweak,
    Unknown,
}

impl ModType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ModType::PakIostore => "pak_iostore",
            ModType::LogicMod => "logic_mod",
            ModType::Ue4ssLua => "ue4ss_lua",
            ModType::Ue4ssCpp => "ue4ss_cpp",
            ModType::Ue4ssFramework => "ue4ss_framework",
            ModType::Ue4ssSignatures => "ue4ss_signatures",
            ModType::IniTweak => "ini_tweak",
            ModType::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameProfile {
    pub game_name: String,
    pub install_dir: String,
    pub project_name: String,
    pub appdata_config_dir: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModEntry {
    pub id: String,
    pub name: String,
    pub mod_type: ModType,
    pub source_dir: String,
    pub enabled: bool,
    pub load_order: usize,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetRoot {
    Install,
    AppData,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeploymentAction {
    pub mod_id: String,
    pub source_rel_path: String,
    pub target_rel_path: String,
    pub target_root: TargetRoot,
    pub is_ini_fragment: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeploymentConflict {
    pub target_rel_path: String,
    pub winner_mod_id: String,
    pub overridden_mod_ids: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct DeploymentPlan {
    pub actions: Vec<DeploymentAction>,
    pub conflicts: Vec<DeploymentConflict>,
    pub ue4ss_enabled_mods: Vec<String>,
    pub warnings: Vec<String>,
}
