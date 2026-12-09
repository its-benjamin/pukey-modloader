# pukey-modloader

Mod loader and Lua API for [PUKEY GODDESS SHOT TRICK](https://store.steampowered.com/app/4150720/PUKEY_GODDESS_SHOT_TRICK/) (Drunken Goddess Reflux).

Drop mod folders or `.zip` archives into `mods/`, double-click `pukey-mm.exe`, and press Enter to sync and launch. Supports `.pak`/`.utoc`/`.ucas` asset mods, `LogicMods`, UE4SS Lua/C++ mods, and `.ini` tweaks.

## Install

1. Download `pukey-mm-*-win64.zip` from [Releases](../../releases) and extract it anywhere.
2. Put mod folders or `.zip` files inside `mods/` (including UE4SS if you use Lua mods).
3. Double-click `pukey-mm.exe` and choose option `1` (Sync mods and launch game).

## Commands

| Command | Action |
| :--- | :--- |
| `pukey-mm.exe sync` | Scans `mods/` and deploys everything into the game |
| `pukey-mm.exe sync --dry-run` | Previews deployed files and conflicts without modifying the game |
| `pukey-mm.exe sync --launch` | Syncs mods and launches the game via Steam |
| `pukey-mm.exe status` | Lists mods, load order, and checks if Steam updated the game `.exe` |
| `pukey-mm.exe purge` | Removes deployed files and rolls back managed `.ini` blocks |
| `pukey-mm.exe init-mod <Name>` | Creates a starter Lua, INI, or asset mod inside `mods/` |

Prefix a mod folder with `_` (such as `_02_NoHandLimit`) to disable it without deleting it.

## Examples

Copy any folder from [examples/](examples/) into `mods/` and run `.\pukey-mm.exe sync`:

- `examples/02_NoHandLimit`: raises the card hand limit to 999
- `examples/03_HotkeyStats`: F6 sets max alcohol to 999, F8 sets coins to 9999
- `examples/04_SharpenGraphics`: simple `Engine.ini` sharpening tweak
- `examples/05_GameplayHooks`: F5 logs live stats to `UE4SS.log`, F7 toggles Sobriety Lock

## Making mods

Run `pukey-mm.exe init-mod MyMod` to create a template, then check [docs/MODDING_WIKI.md](docs/MODDING_WIKI.md) for the `PukeyAPI` reference, game classes, and asset packaging notes.

## Build from source

```powershell
cargo test
cargo build --release
```

Output binary: `target/release/pukey-mm.exe`.
