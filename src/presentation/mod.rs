use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::{Parser, Subcommand, ValueEnum};

use crate::application::ModHandlerService;
use crate::infrastructure::{
    JsonStateStore, LocalFileSystem, ManagedIniMerger, PukeyGameDetector,
};

const STEAM_APP_ID: &str = "5253020";

#[derive(Parser, Debug)]
#[command(
    name = "pukey-mm",
    version,
    about = "Headless UE5 drop-folder mod handler for PUKEY GODDESS SHOT TRICK"
)]
pub struct Cli {
    /// Folder containing extracted mod subfolders
    #[arg(long, default_value = "mods", global = true)]
    pub mods_dir: PathBuf,

    /// Override game installation directory
    #[arg(long, global = true)]
    pub game_dir: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum ModTemplateKind {
    Lua,
    Ini,
    Pak,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Detect the game installation and save profile
    Detect,
    /// Scan mods folder, auto-classify, and inject into the game
    Sync {
        /// Preview what will be deployed without modifying game files
        #[arg(long)]
        dry_run: bool,
        /// Launch the game via Steam after syncing
        #[arg(long)]
        launch: bool,
    },
    /// Show detected profile and discovered/deployed mods
    Status,
    /// Cleanly remove all deployed mod files and roll back INI tweaks
    Purge,
    /// Scaffold a starter mod folder inside mods/
    InitMod {
        /// Folder name for the new mod (e.g. 10_MyMod)
        name: String,
        /// Template type to generate
        #[arg(long, value_enum, default_value = "lua")]
        kind: ModTemplateKind,
    },
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let cwd = std::env::current_dir()?;
    let state_path = cwd.join(".pukey_mm").join("state.json");

    let service = ModHandlerService::new(
        LocalFileSystem,
        JsonStateStore::new(state_path),
        PukeyGameDetector,
        ManagedIniMerger,
    );

    let command = match cli.command {
        Some(cmd) => cmd,
        None => {
            return run_interactive_menu(&service, &cwd, &cli.mods_dir);
        }
    };

    execute_command(&service, &cwd, &cli.mods_dir, cli.game_dir.as_deref(), command)
}

fn run_interactive_menu<F, S, D, I>(
    service: &ModHandlerService<F, S, D, I>,
    cwd: &Path,
    mods_dir_arg: &Path,
) -> Result<(), Box<dyn std::error::Error>>
where
    F: crate::application::FileSystem,
    S: crate::application::StateStore,
    D: crate::application::GameDetector,
    I: crate::application::IniMerger,
{
    let mods_dir = if mods_dir_arg.is_absolute() {
        mods_dir_arg.to_path_buf()
    } else {
        cwd.join(mods_dir_arg)
    };
    fs::create_dir_all(&mods_dir)?;

    loop {
        println!();
        println!("=== pukey-modloader ===");
        match service.get_state() {
            Ok(st) if st.profile.is_some() => {
                println!("Game: {}", st.profile.unwrap().install_dir);
            }
            _ => match service.detect_game(None) {
                Ok(p) => println!("Game: {}", p.install_dir),
                Err(_) => println!("Game: not found (run with --game-dir <path>)"),
            },
        }
        println!("Mods folder: {}", mods_dir.display());
        println!();
        println!("  1. Sync mods and launch game");
        println!("  2. Sync mods only");
        println!("  3. Toggle a mod ON / OFF");
        println!("  4. Open mods folder in Explorer");
        println!("  5. Show mods and status");
        println!("  6. Purge (return to vanilla)");
        println!("  7. Create a new Lua mod template");
        println!("  0. Exit");
        print!("\nSelect [1]: ");
        io::stdout().flush()?;

        let mut input = String::new();
        if io::stdin().read_line(&mut input)? == 0 {
            break;
        }
        let choice = input.trim();
        let cmd = match choice {
            "" | "1" => Some(Commands::Sync {
                dry_run: false,
                launch: true,
            }),
            "2" => Some(Commands::Sync {
                dry_run: false,
                launch: false,
            }),
            "3" => {
                if let Err(err) = toggle_mod_interactive(&mods_dir) {
                    eprintln!("Error: {err}");
                }
                continue;
            }
            "4" => {
                #[cfg(target_os = "windows")]
                {
                    let _ = Command::new("explorer").arg(&mods_dir).spawn();
                }
                println!("Opened {}", mods_dir.display());
                continue;
            }
            "5" => Some(Commands::Status),
            "6" => Some(Commands::Purge),
            "7" => {
                print!("New mod folder name (e.g. 10_MyMod): ");
                io::stdout().flush()?;
                let mut name = String::new();
                io::stdin().read_line(&mut name)?;
                let trimmed = name.trim();
                if trimmed.is_empty() {
                    println!("Cancelled.");
                    continue;
                }
                Some(Commands::InitMod {
                    name: trimmed.to_string(),
                    kind: ModTemplateKind::Lua,
                })
            }
            "0" | "q" | "quit" => break,
            _ => {
                println!("Unknown option: {choice}");
                continue;
            }
        };

        if let Some(c) = cmd {
            if let Err(err) = execute_command(service, cwd, mods_dir_arg, None, c) {
                eprintln!("Error: {err}");
            }
        }
    }
    Ok(())
}

fn toggle_mod_interactive(mods_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(mods_dir)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort_by(|a, b| {
        a.file_name()
            .unwrap_or_default()
            .to_ascii_lowercase()
            .cmp(&b.file_name().unwrap_or_default().to_ascii_lowercase())
    });

    if dirs.is_empty() {
        println!("No mod folders found in {}.", mods_dir.display());
        return Ok(());
    }

    println!();
    for (i, d) in dirs.iter().enumerate() {
        let name = d.file_name().unwrap_or_default().to_string_lossy();
        let state = if name.starts_with('_') || name.starts_with('.') {
            "OFF"
        } else {
            "ON "
        };
        println!("  {}. [{}] {}", i + 1, state, name);
    }
    print!("\nEnter mod number to toggle (0 to cancel): ");
    io::stdout().flush()?;
    let mut pick = String::new();
    io::stdin().read_line(&mut pick)?;
    let idx: usize = match pick.trim().parse::<usize>() {
        Ok(n) if n >= 1 && n <= dirs.len() => n - 1,
        _ => return Ok(()),
    };

    let target = &dirs[idx];
    let name = target.file_name().unwrap_or_default().to_string_lossy().to_string();
    let new_name = if let Some(stripped) = name.strip_prefix('_') {
        stripped.to_string()
    } else {
        format!("_{name}")
    };
    let dest = mods_dir.join(&new_name);
    fs::rename(target, &dest)?;
    println!("Renamed {name} -> {new_name}. Run option 1 or 2 to apply.");
    Ok(())
}

fn extract_dropped_zips(mods_dir: &Path) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    if !mods_dir.is_dir() {
        return Ok(vec![]);
    }
    let mut extracted = Vec::new();
    for entry in fs::read_dir(mods_dir)?.filter_map(Result::ok) {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_zip = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|e| e.eq_ignore_ascii_case("zip"))
            .unwrap_or(false);
        if !is_zip {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let dest_dir = mods_dir.join(stem);
        if dest_dir.exists() {
            continue;
        }
        fs::create_dir_all(&dest_dir)?;
        let file = fs::File::open(&path)?;
        let mut archive = zip::ZipArchive::new(file)?;
        for i in 0..archive.len() {
            let mut zf = archive.by_index(i)?;
            let Some(enclosed) = zf.enclosed_name().map(|p| p.to_path_buf()) else {
                continue; // skip unsafe zip-slip paths
            };
            let out_path = dest_dir.join(enclosed);
            if zf.is_dir() {
                fs::create_dir_all(&out_path)?;
            } else {
                if let Some(parent) = out_path.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut out_file = fs::File::create(&out_path)?;
                io::copy(&mut zf, &mut out_file)?;
            }
        }
        extracted.push(stem.to_string());
    }
    Ok(extracted)
}

fn execute_command<F, S, D, I>(
    service: &ModHandlerService<F, S, D, I>,
    cwd: &Path,
    mods_dir_arg: &Path,
    game_dir: Option<&Path>,
    command: Commands,
) -> Result<(), Box<dyn std::error::Error>>
where
    F: crate::application::FileSystem,
    S: crate::application::StateStore,
    D: crate::application::GameDetector,
    I: crate::application::IniMerger,
{
    match command {
        Commands::Detect => {
            let profile = service.detect_game(game_dir)?;
            println!("Detected: {}", profile.game_name);
            println!("  Install : {}", profile.install_dir);
            println!("  AppData : {}", profile.appdata_config_dir);
        }
        Commands::Sync { dry_run, launch } => {
            if let Some(dir) = game_dir {
                service.detect_game(Some(dir))?;
            }
            let mods_dir = if mods_dir_arg.is_absolute() {
                mods_dir_arg.to_path_buf()
            } else {
                cwd.join(mods_dir_arg)
            };
            if !dry_run {
                let extracted = extract_dropped_zips(&mods_dir)?;
                for name in extracted {
                    println!("Extracted zip mod: {name}");
                }
            }
            // Auto-install bundled PukeyAPI.lua into UE4SS shared/ if present
            let bundled_api = cwd.join("pukey_api").join("PukeyAPI.lua");
            let ue4ss_shared = mods_dir
                .join("00_UE4SS")
                .join("ue4ss")
                .join("Mods")
                .join("shared")
                .join("PukeyAPI");
            if !dry_run && bundled_api.exists() && mods_dir.join("00_UE4SS").is_dir() {
                let _ = fs::create_dir_all(&ue4ss_shared);
                let _ = fs::copy(&bundled_api, ue4ss_shared.join("PukeyAPI.lua"));
            }
            let result = service.sync_folder(&mods_dir, dry_run)?;
            let prefix = if result.dry_run { "[DRY-RUN] " } else { "" };
            println!("{prefix}Synced from: {}", mods_dir.display());
            println!("  Deployed files : {}", result.deployed_count);
            println!("  INI files      : {}", result.ini_updated_count);
            if !result.ue4ss_enabled.is_empty() {
                println!("  UE4SS enabled  : {}", result.ue4ss_enabled.join(", "));
            }
            if result.dry_run && !result.planned_targets.is_empty() {
                println!("  Planned targets:");
                for t in &result.planned_targets {
                    println!("    -> {t}");
                }
            }
            if !result.conflicts.is_empty() {
                println!("  Conflicts ({}):", result.conflicts.len());
                for c in &result.conflicts {
                    println!(
                        "    ! {}: winner={} (overrode {})",
                        c.target_rel_path,
                        c.winner_mod_id,
                        c.overridden_mod_ids.join(", ")
                    );
                }
            }
            for w in &result.warnings {
                println!("  WARNING: {w}");
            }
            if launch && !dry_run {
                println!("Launching Steam AppID {STEAM_APP_ID}...");
                #[cfg(target_os = "windows")]
                {
                    let _ = Command::new("cmd")
                        .args(["/C", "start", "", &format!("steam://rungameid/{STEAM_APP_ID}")])
                        .spawn();
                }
            }
        }
        Commands::Status => {
            let state = service.get_state()?;
            if let Some(p) = &state.profile {
                println!("Game: {}", p.install_dir);
                if let Some((old_fp, new_fp)) = service.check_game_updated()? {
                    println!(
                        "  WARNING: GAME UPDATE DETECTED ({old_fp} -> {new_fp}). Re-sync or run 'pukey-mm purge' if UE4SS crashes."
                    );
                } else if let Some(fp) = &state.game_exe_fingerprint {
                    println!("  Exe fingerprint: {fp} (matches)");
                }
            } else {
                println!("Game: (not configured yet — run 'pukey-mm detect' or 'pukey-mm sync')");
            }
            println!("Mods ({}):", state.mods.len());
            let mut mods = state.mods;
            mods.sort_by_key(|m| m.load_order);
            for m in mods {
                let flag = if m.enabled { "ON " } else { "OFF" };
                println!(
                    "  [{flag}] {:02}  {:<28} ({})",
                    m.load_order,
                    m.name,
                    m.mod_type.as_str()
                );
            }
            println!("Deployed files tracked: {}", state.deployed_files.len());
        }
        Commands::Purge => {
            let removed = service.purge()?;
            println!("Purged {removed} deployed file(s) and rolled back managed INI blocks.");
        }
        Commands::InitMod { name, kind } => {
            let mods_dir = if mods_dir_arg.is_absolute() {
                mods_dir_arg.to_path_buf()
            } else {
                cwd.join(mods_dir_arg)
            };
            let mod_dir = mods_dir.join(&name);
            if mod_dir.exists() {
                return Err(format!("Mod folder already exists: {}", mod_dir.display()).into());
            }
            match kind {
                ModTemplateKind::Lua => {
                    let scripts_dir = mod_dir.join("Scripts");
                    fs::create_dir_all(&scripts_dir)?;
                    let template = format!(
                        "-- {name}: Lua mod using PukeyAPI\n\
                         local Pukey = require(\"PukeyAPI\")\n\n\
                         Pukey.register_mod({{\n\
                         \tid = \"{name}\",\n\
                         \tname = \"{name}\",\n\
                         \tversion = \"0.1.0\",\n\
                         \tauthor = \"YourName\",\n\
                         }})\n\n\
                         Pukey.on_key(Key.F10, function()\n\
                         \tPukey.log(\"{name}\", \"F10 pressed!\")\n\
                         end)\n"
                    );
                    fs::write(scripts_dir.join("main.lua"), template)?;
                }
                ModTemplateKind::Ini => {
                    fs::create_dir_all(&mod_dir)?;
                    let template = "[SystemSettings]\n; Add Unreal Engine CVars below\n; r.Tonemapper.Sharpen=0.5\n";
                    fs::write(mod_dir.join("Engine.ini"), template)?;
                }
                ModTemplateKind::Pak => {
                    fs::create_dir_all(&mod_dir)?;
                    let template = "Place your UE5 IoStore triad (.pak + .utoc + .ucas) in this folder.\n\
                                    Then run `pukey-mm.exe sync` to deploy to Content/Paks/~mods/.\n";
                    fs::write(mod_dir.join("README.txt"), template)?;
                }
            }
            println!("Created starter {:?} mod at: {}", kind, mod_dir.display());
            println!("Run 'pukey-mm sync' when ready to inject it.");
        }
    }

    Ok(())
}
