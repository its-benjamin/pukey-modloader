use std::collections::HashSet;
use std::path::Path;

use crate::domain::ModType;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassificationResult {
    pub mod_type: ModType,
    pub warnings: Vec<String>,
}

fn normalize_paths(paths: &[String]) -> Vec<String> {
    paths
        .iter()
        .map(|p| p.replace('\\', "/").trim_start_matches("./").to_string())
        .filter(|p| !p.is_empty() && !p.ends_with('/'))
        .collect()
}

pub fn classify_mod_files(relative_paths: &[String]) -> ClassificationResult {
    let files = normalize_paths(relative_paths);
    if files.is_empty() {
        return ClassificationResult {
            mod_type: ModType::Unknown,
            warnings: vec!["Folder contains no files.".to_string()],
        };
    }

    let lower: Vec<String> = files.iter().map(|f| f.to_ascii_lowercase()).collect();
    let basenames: HashSet<&str> = lower
        .iter()
        .filter_map(|f| Path::new(f).file_name().and_then(|s| s.to_str()))
        .collect();
    let extensions: HashSet<String> = lower
        .iter()
        .filter_map(|f| {
            Path::new(f)
                .extension()
                .and_then(|s| s.to_str())
                .map(|e| format!(".{e}"))
        })
        .collect();

    // 1. UE4SS framework itself
    if basenames.contains("ue4ss.dll")
        || (basenames.contains("dwmapi.dll") && lower.iter().any(|f| f.contains("ue4ss")))
    {
        return ClassificationResult {
            mod_type: ModType::Ue4ssFramework,
            warnings: vec![],
        };
    }

    // 1b. UE4SS AOB signature override pack (UE4SS_Signatures/*.lua)
    if lower
        .iter()
        .any(|f| f.starts_with("ue4ss_signatures/") || f.contains("/ue4ss_signatures/"))
    {
        return ClassificationResult {
            mod_type: ModType::Ue4ssSignatures,
            warnings: vec![],
        };
    }

    // 2. Pak / IoStore containers (LogicMod vs ~mods)
    let pak_like: Vec<&String> = lower
        .iter()
        .filter(|f| f.ends_with(".pak") || f.ends_with(".utoc") || f.ends_with(".ucas"))
        .collect();
    if !pak_like.is_empty() {
        let is_logic = basenames.contains("ue4sslogicmod.info")
            || lower.iter().any(|f| f.ends_with(".logicmod"))
            || lower
                .iter()
                .any(|f| f.contains("/logicmods/") || f.starts_with("logicmods/"));

        if is_logic {
            return ClassificationResult {
                mod_type: ModType::LogicMod,
                warnings: vec![],
            };
        }

        let has_pak = pak_like.iter().any(|f| f.ends_with(".pak"));
        let has_utoc = pak_like.iter().any(|f| f.ends_with(".utoc"));
        let has_ucas = pak_like.iter().any(|f| f.ends_with(".ucas"));
        let mut warnings = Vec::new();
        if has_pak && !(has_utoc && has_ucas) {
            warnings.push(
                "Standalone .pak detected without .utoc/.ucas. This game uses UE5 IoStore; cooked assets require a .utoc/.ucas triad."
                    .to_string(),
            );
        } else if has_utoc != has_ucas {
            warnings.push("Incomplete IoStore container: .utoc and .ucas must be paired.".to_string());
        }
        return ClassificationResult {
            mod_type: ModType::PakIostore,
            warnings,
        };
    }

    // 3. UE4SS Lua script mod
    if lower
        .iter()
        .any(|f| f.ends_with("scripts/main.lua") || f == "main.lua")
    {
        return ClassificationResult {
            mod_type: ModType::Ue4ssLua,
            warnings: vec![],
        };
    }

    // 4. UE4SS native C++ mod
    if lower.iter().any(|f| f.ends_with("dlls/main.dll")) {
        return ClassificationResult {
            mod_type: ModType::Ue4ssCpp,
            warnings: vec![],
        };
    }

    // 5. INI tweak fragments
    let allowed_ini: HashSet<String> = [".ini", ".txt", ".md"]
        .into_iter()
        .map(String::from)
        .collect();
    if extensions.contains(".ini") && extensions.is_subset(&allowed_ini) {
        return ClassificationResult {
            mod_type: ModType::IniTweak,
            warnings: vec![],
        };
    }

    ClassificationResult {
        mod_type: ModType::Unknown,
        warnings: vec![
            "Could not auto-detect mod type. Expected .pak/.utoc/.ucas, UE4SS Scripts/main.lua, or .ini."
                .to_string(),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_iostore_triad() {
        let res = classify_mod_files(&[
            "MyMod_P.pak".into(),
            "MyMod_P.utoc".into(),
            "MyMod_P.ucas".into(),
        ]);
        assert_eq!(res.mod_type, ModType::PakIostore);
        assert!(res.warnings.is_empty());
    }

    #[test]
    fn warns_on_standalone_pak() {
        let res = classify_mod_files(&["Legacy.pak".into()]);
        assert_eq!(res.mod_type, ModType::PakIostore);
        assert!(res.warnings.iter().any(|w| w.contains("IoStore")));
    }

    #[test]
    fn detects_logic_mod() {
        let res = classify_mod_files(&[
            "CoolBP.pak".into(),
            "CoolBP.utoc".into(),
            "CoolBP.ucas".into(),
            "ue4sslogicmod.info".into(),
        ]);
        assert_eq!(res.mod_type, ModType::LogicMod);
    }

    #[test]
    fn detects_ue4ss_lua_and_framework_and_ini() {
        assert_eq!(
            classify_mod_files(&["FreeCam/Scripts/main.lua".into()]).mod_type,
            ModType::Ue4ssLua
        );
        assert_eq!(
            classify_mod_files(&["dwmapi.dll".into(), "ue4ss/UE4SS.dll".into()]).mod_type,
            ModType::Ue4ssFramework
        );
        assert_eq!(
            classify_mod_files(&["Engine.ini".into()]).mod_type,
            ModType::IniTweak
        );
    }
}
