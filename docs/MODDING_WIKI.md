# PUKEY GODDESS SHOT TRICK Modding Wiki

Technical reference for building mods for PUKEY GODDESS SHOT TRICK (Drunken Goddess Reflux, internal project `Bacchus`, Unreal Engine 5.8).

## 1. Game paths and packaging

Default Steam install layout:

```text
PUKEY_GODDESS_SHOT_TRICK/
├── PUKEY_GODDESS_SHOT_TRICK/
│   ├── Binaries/Win64/
│   │   ├── PUKEY_GODDESS_SHOT_TRICK-Win64-Shipping.exe
│   │   ├── dwmapi.dll              (UE4SS proxy loader)
│   │   └── ue4ss/
│   │       ├── UE4SS.log           (runtime log for all Lua mods)
│   │       ├── UE4SS_Signatures/   (optional AOB signature overrides)
│   │       └── Mods/
│   │           ├── mods.txt
│   │           ├── shared/PukeyAPI/PukeyAPI.lua
│   │           └── <YourMod>/Scripts/main.lua
│   └── Content/Paks/
│       ├── global.ucas / global.utoc
│       ├── PUKEY_GODDESS_SHOT_TRICK-Windows.pak / .ucas / .utoc
│       ├── ~mods/                  (IoStore asset mods)
│       └── LogicMods/              (Blueprint mods)
```

User config files live in:
`%LOCALAPPDATA%\PUKEY_GODDESS_SHOT_TRICK\Saved\Config\Windows\` (`GameUserSettings.ini`, `Engine.ini`).

The game uses IoStore (`.utoc` + `.ucas` + `.pak`) and has no `.sig` pak signature file, so `~mods` works without a signature bypass.

## 2. Mod types and load order

Put extracted mod folders inside `mods/` next to `pukey-mm.exe` and run `.\pukey-mm.exe sync`. Each folder is routed by its contents:

| Mod type | Expected files | Target path |
| :--- | :--- | :--- |
| UE4SS framework | `dwmapi.dll` + `ue4ss/` | `PUKEY_GODDESS_SHOT_TRICK/Binaries/Win64/` |
| UE4SS Lua mod | `Scripts/main.lua` | `PUKEY_GODDESS_SHOT_TRICK/Binaries/Win64/ue4ss/Mods/<ModName>/` |
| UE4SS C++ mod | `dlls/main.dll` | `PUKEY_GODDESS_SHOT_TRICK/Binaries/Win64/ue4ss/Mods/<ModName>/` |
| UE4SS signatures | `UE4SS_Signatures/*.lua` | `PUKEY_GODDESS_SHOT_TRICK/Binaries/Win64/ue4ss/UE4SS_Signatures/` |
| IoStore asset mod | `.pak` + `.utoc` + `.ucas` | `PUKEY_GODDESS_SHOT_TRICK/Content/Paks/~mods/` (prefixed `001_..._P`) |
| Blueprint LogicMod | `.pak`/`.utoc`/`.ucas` + `ue4sslogicmod.info` | `PUKEY_GODDESS_SHOT_TRICK/Content/Paks/LogicMods/` |
| INI tweak | `Engine.ini` or `GameUserSettings.ini` | `%LOCALAPPDATA%\PUKEY_GODDESS_SHOT_TRICK\Saved\Config\Windows\` |

Folders load alphabetically (`00_UE4SS`, `02_NoHandLimit`, `05_MyMod`). Prefix a folder with `_` to disable it without deleting it. Run `.\pukey-mm.exe purge` to remove all deployed files and roll back managed INI blocks.

## 3. Setting up Lua modding

1. Download a UE 5.8 compatible experimental build of RE-UE4SS and extract it to `mods/00_UE4SS/`.
2. Open `mods/00_UE4SS/ue4ss/Mods/mods.txt` and set `CheatManagerEnablerMod`, `ConsoleCommandsMod`, and `ConsoleEnablerMod` to `0` (they hook `PlayerController:ClientRestart`, which crashes UE 5.8 Shipping builds).
3. Copy `pukey_api/PukeyAPI.lua` into `mods/00_UE4SS/ue4ss/Mods/shared/PukeyAPI/PukeyAPI.lua`.
4. Scaffold a new mod with `.\pukey-mm.exe init-mod 10_MyMod`, edit `mods/10_MyMod/Scripts/main.lua`, and run `.\pukey-mm.exe sync`.

## 4. Recipes

### Change hand limit

```lua
local Pukey = require("PukeyAPI")

Pukey.register_mod({ id = "NoHandLimit", name = "No Hand Limit", version = "1.0.0", author = "You" })
Pukey.set_hand_limit(999, "NoHandLimit")
```

### Hotkey to change coins or max alcohol

```lua
local Pukey = require("PukeyAPI")

local TARGETS = { "BP_Drinker_Player_C", "BP_MainGameDirector_C", "GameInstance", "Actor" }

Pukey.on_key(Key.F8, function()
    Pukey.set_property(TARGETS, "CurrentCoins", 9999, "CoinMod")
end)

Pukey.on_key(Key.F6, function()
    Pukey.set_property(TARGETS, "CurrentAlcoholMax", 999, "AlcoholMod")
end)
```

### Load a loose image as a texture

```lua
local Pukey = require("PukeyAPI")

Pukey.on_key(Key.F9, function()
    local tex = Pukey.load_texture("C:\\path\\to\\custom.png", "TexMod")
    if tex then
        Pukey.log("TexMod", "Loaded texture: " .. tex:GetFullName())
    end
end)
```

`Pukey.load_texture` keeps a strong Lua reference so Unreal does not garbage-collect the transient texture.

### Asset replacement mod (IoStore)

Standalone `.pak` files are ignored for cooked assets. To replace textures, flipbooks, materials, audio, or UI:

1. Inspect original asset paths in `PUKEY_GODDESS_SHOT_TRICK-Windows.utoc` using FModel.
2. Cook or convert your replacement assets into a `.pak` + `.utoc` + `.ucas` triad (using Retoc or UnrealReZen) with matching internal paths.
3. Put all three files in `mods/05_MyAssets/` and run `.\pukey-mm.exe sync`.

### INI tweak mod

Run `.\pukey-mm.exe init-mod 08_Sharpen --kind ini` and edit `mods/08_Sharpen/Engine.ini`:

```ini
[SystemSettings]
r.Tonemapper.Sharpen=0.5
```

`pukey-mm.exe` injects INI fragments inside marker comments and removes only those markers on `purge`, leaving user settings intact.

## 5. PukeyAPI reference

- `Pukey.register_mod({ id, name, version, author })`: registers your mod in `Pukey.mods`.
- `Pukey.on_game_thread(fn)`: runs `fn` on the Unreal game thread inside `pcall`.
- `Pukey.on_tick(interval_ms, fn, mod_id)`: runs `fn` periodically on the game thread and auto-disables after 5 consecutive errors.
- `Pukey.on_key(key, fn)`: binds a hotkey on the game thread.
- `Pukey.set_property(class_names, prop_name, value, mod_id)`: updates a reflected `UProperty` on valid live instances.
- `Pukey.set_hand_limit(limit, mod_id)`: keeps `BaseHandLimit` set to `limit`.
- `Pukey.load_texture(abs_image_path, mod_id)`: imports a PNG/JPG/WebP file as a `UTexture2D` and pins it against GC.
- `Pukey.reset_cache()`: clears log deduplication state.
- `Pukey.log(mod_id, message)`: prints a tagged line to `UE4SS.log`.

## 6. Verified game internals

Extracted directly from `PUKEY_GODDESS_SHOT_TRICK-Win64-Shipping.exe` and `PUKEY_GODDESS_SHOT_TRICK-Windows.utoc`.

### Core Blueprints
- `BP_Drinker_Player`, `BP_MainGameDirector`
- `BP_GameMode_MainGame`, `BP_PlayerController_MainGame`
- `BP_GameMode_Boot`, `BP_PlayerController_Boot`
- `BP_SkillCard`, `BP_SkillCardPlacementHandler`
- `BP_SkillItem`, `BP_SkillItemPlacementHandler`
- `BP_DrinkPlacementHandler`, `BP_GrassPlacementHandler`
- `BP_Player_Search`, `BP_LookPlayerCamera`, `BP_MainGame_AudioDirector`

### Skill effect Blueprints
- Cards: `BP_SkillEffect_AddDrawCard`, `BP_SkillEffect_AddDrawCardByAlcoh`, `BP_SkillEffect_ChangeOtherCardRandom`, `BP_SkillEffect_ClearCards`
- Alcohol: `BP_SkillEffect_AddAlcoholMax`, `BP_SkillEffect_AddAlcoholToPlayer`, `BP_SkillEffect_SetCurrentAlcoholPlayer`, `BP_SkillEffect_GiveDeltaAlcohol`, `BP_SkillEffect_OffsetAlcoholResult`, `BP_SkillEffect_ReduceAlcoholResultRandom`, `BP_SkillEffect_Tolerance`
- Coins: `BP_SkillEffect_AddCoin`, `BP_SkillEffect_MultiplyCoin`, `BP_SkillEffect_FixCoinFlipResult`, `BP_SkillEffect_RecoverByCoinFlip`
- Glasses and Fam: `BP_SkillEffect_OpenCenterGlass`, `BP_SkillEffect_OpenGlassAlcohol`, `BP_SkillEffect_RemoveGlass`, `BP_SkillEffect_ReverseGlassSelect`, `BP_SkillEffect_SelectGlassTwice`, `BP_SkillEffect_CancelFamSkill`

### Levels (`LV_*`)
- Main game: `LV_Sandbox_MainGame`, `LV_Sandbox_MainGame_GamePlay`, `LV_Sandbox_MainGame_Env`, `LV_Sandbox_MainGame_Light_MainGame`, `LV_Sandbox_MainGame_Fog_MainGame`, `LV_Sandbox_MainGame_Prop`, `LV_Sandbox_MainGame_Sequencer`
- Search / bar: `LV_Sandbox_SearchMode_Fam`, `LV_Sandbox_MainGame_Light_Search`
- Opening: `LV_Sandbox_Opening_Env`, `LV_Sandbox_Opening_Light`, `LV_Sandbox_Opening_Prop`

### DataTables (`DT_*`) and DataAssets (`DA_*`)
- DataTables: `DT_PlayerLevelStatus`, `DT_StaffRoll`, `DT_StaffRoll_Ending`, `DT_TargetPreset_Interact`
- DataAssets: `DA_FamSkillItem_0001` through `DA_FamSkillItem_0019`

### Media players (`MP_*`)
- `MP_Boot_Fam`, `MP_Comic_Movie`, `MP_EventScript`, `MP_Logo`, `MP_MainGame_Fam_00`, `MP_MainGame_Fam_01`, `MP_MainGame_Runskill`

### Confirmed C++ properties and functions
- Hand limit: `BaseHandLimit`, `GetBaseHandLimit`, `GetHandLimit`, `GetHandLimitBonus`, `Text_HandLimit`
- Coins: `CurrentCoins`, `MaxCoins`, `GetCoin`, `SetCoin`, `AddCoin`, `AddCoinAmount`, `GetRoundCoinGainedMultiplier`, `GetTrickUseCoinCost`
- Alcohol: `CurrentAlcohol`, `CurrentAlcoholMax`, `MaxAlcoholMax`, `PlayerAlcohol`, `GetAlcohol`, `GetAlcoholMax`, `GetAlcoholPercent`, `GetBaseAlcoholMax`, `SetAlcoholMax`, `SetCurrentAlcohol`, `AddAlcoholMax`, `AddCurrentAlcohol`

## 7. Debugging and game updates

- Read `PUKEY_GODDESS_SHOT_TRICK\Binaries\Win64\ue4ss\UE4SS.log` after every launch to check mod load status and Lua errors.
- Each UE4SS Lua mod runs in its own Lua state. Shared libraries must go in `ue4ss/Mods/shared/<LibName>/` and be loaded with `require(...)`.
- Run `.\pukey-mm.exe status` after a Steam update. If the game `.exe` changed, `pukey-mm` prints a warning. If the game crashes after an update, run `.\pukey-mm.exe purge` to return to vanilla until UE4SS or `UE4SS_Signatures` is updated.
