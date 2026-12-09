use std::collections::BTreeMap;
use std::path::Path;

use crate::domain::{
    DeploymentAction, DeploymentConflict, DeploymentPlan, GameProfile, ModEntry, ModType,
    TargetRoot,
};

pub fn sanitize_folder_name(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches(|c| c == '.' || c == '_');
    if trimmed.is_empty() {
        "mod".to_string()
    } else {
        trimmed.to_string()
    }
}

fn strip_common_root(rel_paths: &[String], anchor: &str) -> Vec<(String, String)> {
    let mut prefix = String::new();
    for p in rel_paths {
        let norm = p.replace('\\', "/");
        let parts: Vec<&str> = norm.split('/').collect();
        if let Some(idx) = parts.iter().position(|part| part.eq_ignore_ascii_case(anchor)) {
            if idx > 0 {
                prefix = format!("{}/", parts[..idx].join("/"));
            }
            break;
        }
    }

    rel_paths
        .iter()
        .map(|p| {
            let norm = p.replace('\\', "/");
            let dest = if !prefix.is_empty() && norm.starts_with(&prefix) {
                norm[prefix.len()..].to_string()
            } else {
                norm.clone()
            };
            (norm, dest)
        })
        .collect()
}

fn is_pak_ext(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("pak" | "utoc" | "ucas")
    )
}

pub fn build_deployment_plan(profile: &GameProfile, mods: &[ModEntry]) -> DeploymentPlan {
    let mut raw_actions: Vec<DeploymentAction> = Vec::new();
    let mut ue4ss_enabled: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    let mut ordered: Vec<&ModEntry> = mods.iter().collect();
    ordered.sort_by(|a, b| {
        a.load_order
            .cmp(&b.load_order)
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
            .then_with(|| a.id.cmp(&b.id))
    });

    let proj = &profile.project_name;
    let mut pak_index: usize = 1;

    for m in ordered {
        if !m.enabled {
            continue;
        }

        let mod_folder = sanitize_folder_name(&m.name);
        match m.mod_type {
            ModType::Ue4ssLua | ModType::Ue4ssCpp => {
                ue4ss_enabled.push(mod_folder.clone());
                let anchor = if m.mod_type == ModType::Ue4ssLua {
                    "scripts"
                } else {
                    "dlls"
                };
                for (src_rel, dest_sub) in strip_common_root(&m.files, anchor) {
                    raw_actions.push(DeploymentAction {
                        mod_id: m.id.clone(),
                        source_rel_path: src_rel,
                        target_rel_path: format!(
                            "{proj}/Binaries/Win64/ue4ss/Mods/{mod_folder}/{dest_sub}"
                        ),
                        target_root: TargetRoot::Install,
                        is_ini_fragment: false,
                    });
                }
            }
            ModType::PakIostore => {
                let prefix = format!("{pak_index:03}_");
                pak_index += 1;
                for src_rel in &m.files {
                    let norm = src_rel.replace('\\', "/");
                    let path = Path::new(&norm);
                    if !is_pak_ext(path) {
                        continue;
                    }
                    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("mod");
                    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("pak");
                    let patched_stem = if stem.ends_with("_P") {
                        stem.to_string()
                    } else {
                        format!("{stem}_P")
                    };
                    let target_rel_path = format!(
                        "{proj}/Content/Paks/~mods/{prefix}{patched_stem}.{ext}"
                    );
                    raw_actions.push(DeploymentAction {
                        mod_id: m.id.clone(),
                        source_rel_path: norm,
                        target_rel_path,
                        target_root: TargetRoot::Install,
                        is_ini_fragment: false,
                    });
                }
            }
            ModType::LogicMod => {
                for src_rel in &m.files {
                    let norm = src_rel.replace('\\', "/");
                    let path = Path::new(&norm);
                    if !is_pak_ext(path) {
                        continue;
                    }
                    if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                        let target_rel_path = format!("{proj}/Content/Paks/LogicMods/{name}");
                        raw_actions.push(DeploymentAction {
                            mod_id: m.id.clone(),
                            source_rel_path: norm,
                            target_rel_path,
                            target_root: TargetRoot::Install,
                            is_ini_fragment: false,
                        });
                    }
                }
            }
            ModType::Ue4ssFramework => {
                for src_rel in &m.files {
                    let norm = src_rel.replace('\\', "/").trim_start_matches('/').to_string();
                    raw_actions.push(DeploymentAction {
                        mod_id: m.id.clone(),
                        source_rel_path: norm.clone(),
                        target_rel_path: format!("{proj}/Binaries/Win64/{norm}"),
                        target_root: TargetRoot::Install,
                        is_ini_fragment: false,
                    });
                }
            }
            ModType::Ue4ssSignatures => {
                for (src_rel, dest_sub) in strip_common_root(&m.files, "ue4ss_signatures") {
                    raw_actions.push(DeploymentAction {
                        mod_id: m.id.clone(),
                        source_rel_path: src_rel,
                        target_rel_path: format!("{proj}/Binaries/Win64/ue4ss/{dest_sub}"),
                        target_root: TargetRoot::Install,
                        is_ini_fragment: false,
                    });
                }
            }
            ModType::IniTweak => {
                for src_rel in &m.files {
                    let norm = src_rel.replace('\\', "/");
                    let path = Path::new(&norm);
                    let is_ini = path
                        .extension()
                        .and_then(|s| s.to_str())
                        .map(|s| s.eq_ignore_ascii_case("ini"))
                        .unwrap_or(false);
                    if !is_ini {
                        continue;
                    }
                    if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                        let target_rel_path = name.to_string();
                        raw_actions.push(DeploymentAction {
                            mod_id: m.id.clone(),
                            source_rel_path: norm,
                            target_rel_path,
                            target_root: TargetRoot::AppData,
                            is_ini_fragment: true,
                        });
                    }
                }
            }
            ModType::Unknown => {
                warnings.push(format!("Skipped '{}': unknown mod type.", m.name));
            }
        }
    }

    // Conflict resolution for non-INI targets (higher load_order wins)
    let mut resolved_actions: Vec<DeploymentAction> = Vec::new();
    let mut conflicts: Vec<DeploymentConflict> = Vec::new();
    let mut grouped: BTreeMap<(u8, String), Vec<DeploymentAction>> = BTreeMap::new();

    for action in raw_actions {
        if action.is_ini_fragment {
            resolved_actions.push(action);
            continue;
        }
        let root_key = match action.target_root {
            TargetRoot::Install => 0u8,
            TargetRoot::AppData => 1u8,
        };
        grouped
            .entry((root_key, action.target_rel_path.to_ascii_lowercase()))
            .or_default()
            .push(action);
    }

    for (_key, mut group) in grouped {
        let winner = group.pop().expect("non-empty group");
        if !group.is_empty() {
            conflicts.push(DeploymentConflict {
                target_rel_path: winner.target_rel_path.clone(),
                winner_mod_id: winner.mod_id.clone(),
                overridden_mod_ids: group.into_iter().map(|a| a.mod_id).collect(),
            });
        }
        resolved_actions.push(winner);
    }

    DeploymentPlan {
        actions: resolved_actions,
        conflicts,
        ue4ss_enabled_mods: ue4ss_enabled,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_profile() -> GameProfile {
        GameProfile {
            game_name: "PUKEY GODDESS SHOT TRICK".into(),
            install_dir: r"D:\Games\PUKEY".into(),
            project_name: "PUKEY_GODDESS_SHOT_TRICK".into(),
            appdata_config_dir: r"C:\AppData\PUKEY".into(),
        }
    }

    #[test]
    fn prefixes_iostore_triad_and_adds_patch_suffix() {
        let profile = sample_profile();
        let mods = vec![ModEntry {
            id: "hd".into(),
            name: "HDTextures".into(),
            mod_type: ModType::PakIostore,
            source_dir: "mods/HDTextures".into(),
            enabled: true,
            load_order: 0,
            files: vec!["Tex.pak".into(), "Tex.utoc".into(), "Tex.ucas".into()],
        }];
        let plan = build_deployment_plan(&profile, &mods);
        let targets: Vec<&str> = plan.actions.iter().map(|a| a.target_rel_path.as_str()).collect();
        assert!(targets.contains(&"PUKEY_GODDESS_SHOT_TRICK/Content/Paks/~mods/001_Tex_P.pak"));
        assert!(targets.contains(&"PUKEY_GODDESS_SHOT_TRICK/Content/Paks/~mods/001_Tex_P.utoc"));
        assert!(targets.contains(&"PUKEY_GODDESS_SHOT_TRICK/Content/Paks/~mods/001_Tex_P.ucas"));
        assert!(plan.conflicts.is_empty());
    }

    #[test]
    fn detects_conflict_and_higher_load_order_wins() {
        let profile = sample_profile();
        let mods = vec![
            ModEntry {
                id: "mod_a".into(),
                name: "SharedMod".into(),
                mod_type: ModType::Ue4ssLua,
                source_dir: "mods/a".into(),
                enabled: true,
                load_order: 0,
                files: vec!["Scripts/main.lua".into()],
            },
            ModEntry {
                id: "mod_b".into(),
                name: "SharedMod".into(),
                mod_type: ModType::Ue4ssLua,
                source_dir: "mods/b".into(),
                enabled: true,
                load_order: 1,
                files: vec!["Scripts/main.lua".into()],
            },
        ];
        let plan = build_deployment_plan(&profile, &mods);
        assert_eq!(plan.conflicts.len(), 1);
        assert_eq!(plan.conflicts[0].winner_mod_id, "mod_b");
        assert_eq!(plan.conflicts[0].overridden_mod_ids, vec!["mod_a"]);
    }

    #[test]
    fn routes_ue4ss_signatures_cleanly() {
        let profile = sample_profile();
        let mods = vec![ModEntry {
            id: "sigs".into(),
            name: "CustomSigs".into(),
            mod_type: ModType::Ue4ssSignatures,
            source_dir: "mods/sigs".into(),
            enabled: true,
            load_order: 0,
            files: vec!["UE4SS_Signatures/GUObjectArray.lua".into()],
        }];
        let plan = build_deployment_plan(&profile, &mods);
        assert_eq!(plan.actions.len(), 1);
        assert_eq!(
            plan.actions[0].target_rel_path,
            "PUKEY_GODDESS_SHOT_TRICK/Binaries/Win64/ue4ss/UE4SS_Signatures/GUObjectArray.lua"
        );
    }
}
