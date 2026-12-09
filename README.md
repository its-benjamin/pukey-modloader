# pukey-modloader

Drop-folder mod loader and Lua API for [**PUKEY GODDESS SHOT TRICK**](https://store.steampowered.com/app/4150720/PUKEY_GODDESS_SHOT_TRICK/) (*Drunken Goddess Reflux*, Unreal Engine 5.8).
Single Windows `.exe` (`pukey-mm.exe`), no GUI, no Python or runtimes needed. Supports IoStore `~mods` (`.pak`/`.utoc`/`.ucas`), `LogicMods`, UE4SS Lua/C++ mods, and `.ini` tweaks.

## Install

1. Download `pukey-mm-*-win64.zip` from [Releases](../../releases) and extract it anywhere.
2. Drop extracted mod folders into `mods/` (including UE4SS if you use Lua mods).
3. Double-click `sync_mods.bat` or run:
   ```powershell
   .\pukey-mm.exe sync
   ```
4. Launch the game normally from Steam.

## Commands

| Command | What it does |
| :--- | :--- |
| `pukey-mm.exe sync` | Scans `mods/` and injects everything into the game |
| `pukey-mm.exe sync --dry-run` | Shows what will be injected and flags conflicts without touching game files |
| `pukey-mm.exe sync --launch` | Syncs mods and starts the game via Steam |
| `pukey-mm.exe status` | Shows installed mods, load order, and whether Steam updated the game `.exe` |
| `pukey-mm.exe purge` | Removes all injected files and rolls back managed `.ini` blocks |
| `pukey-mm.exe init-mod <Name>` | Scaffolds a starter Lua, INI, or asset mod inside `mods/` |

Disable a mod without deleting it by prefixing its folder with `_` (for example `_02_NoHandLimit`).

## Making Mods

Run `pukey-mm.exe init-mod MyMod` to generate a working template, then read [docs/MODDING_WIKI.md](docs/MODDING_WIKI.md) for the `PukeyAPI` reference, game classes, and IoStore `.pak`/`.utoc`/`.ucas` packaging notes.

## Build from Source

Requires Rust (`cargo`):
```powershell
cargo test
cargo build --release
```
Output binary: `target/release/pukey-mm.exe`.
