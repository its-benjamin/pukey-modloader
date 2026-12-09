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
- `Pukey.get_property(class_names, prop_name)` and `Pukey.find_first(class_names)`: reads a reflected `UProperty` or returns the first valid live object.
- `Pukey.hook_function(ufunc_path, callback, mod_id)`: safely registers a `RegisterHook` callback with error isolation.
- `Pukey.get_hand_limit()` and `Pukey.set_hand_limit(limit, mod_id)`: reads or locks `BaseHandLimit`.
- `Pukey.get_coins()`, `Pukey.set_coins(n, mod_id)`, `Pukey.add_coins(delta, mod_id)`: reads or updates `CurrentCoins`.
- `Pukey.get_alcohol()`, `Pukey.set_alcohol(n, mod_id)`, `Pukey.get_alcohol_max()`, `Pukey.set_alcohol_max(n, mod_id)`: reads or updates alcohol values.
- `Pukey.get_lp()`, `Pukey.set_lp(n, mod_id)`, `Pukey.get_max_lp()`, `Pukey.set_max_lp(n, mod_id)`: reads or updates player LP.
- `Pukey.load_texture(abs_image_path, mod_id)`: imports a PNG/JPG/WebP file as a `UTexture2D` and pins it against GC.
- `Pukey.reset_cache()`: clears log deduplication state.
- `Pukey.log(mod_id, message)`: prints a tagged line to `UE4SS.log`.

## 6. Verified game internals

Extracted from `PUKEY_GODDESS_SHOT_TRICK-Win64-Shipping.exe` and `PUKEY_GODDESS_SHOT_TRICK-Windows.utoc`.

### Core Blueprints

- `BP_Drinker_Player`: holds the player's match state (current alcohol, max alcohol, hand/turn state). Primary target for player stat mods.
- `BP_MainGameDirector`: coordinates match flow, round transitions, and turn order. Useful for hooking round start/end events.
- `BP_GameMode_MainGame` and `BP_PlayerController_MainGame`: active game mode and input/controller during a match (paired with `BP_GameMode_Boot` and `BP_PlayerController_Boot` on the title screen).
- `BP_SkillCard` and `BP_SkillCardPlacementHandler`: individual skill card actors and the handler that lays them out in the player's hand.
- `BP_SkillItem` and `BP_SkillItemPlacementHandler`: passive/active skill items and their table placement.
- `BP_DrinkPlacementHandler` and `BP_GrassPlacementHandler`: spawn and position drinks and glasses on the table.
- `BP_Player_Search` and `BP_LookPlayerCamera`: exploration/bar-mode player actor and camera (used in `LV_Sandbox_SearchMode_Fam`).
- `BP_MainGame_AudioDirector`: manages match BGM and sound cues.

### Skill effect Blueprints (`BP_SkillEffect_*`)

Each card or skill triggers a dedicated `BP_SkillEffect_*` Blueprint. Hook or inspect these to rebalance existing cards or trigger their effects on demand:

- Card draw and hand manipulation: `BP_SkillEffect_AddDrawCard` (draw extra cards), `BP_SkillEffect_AddDrawCardByAlcoh` (draw scaled by alcohol), `BP_SkillEffect_ChangeOtherCardRandom` (reroll other cards), `BP_SkillEffect_ClearCards` (discard/clear hand).
- Alcohol rules: `BP_SkillEffect_AddAlcoholMax` (increase max alcohol cap), `BP_SkillEffect_AddAlcoholToPlayer` and `BP_SkillEffect_SetCurrentAlcoholPlayer` (modify current intoxication), `BP_SkillEffect_GiveDeltaAlcohol` and `BP_SkillEffect_OffsetAlcoholResult` (adjust drink potency), `BP_SkillEffect_ReduceAlcoholResultRandom`, `BP_SkillEffect_Tolerance` (alcohol resistance).
- Coins and coin flips: `BP_SkillEffect_AddCoin`, `BP_SkillEffect_MultiplyCoin`, `BP_SkillEffect_FixCoinFlipResult` (force coin flip outcome), `BP_SkillEffect_RecoverByCoinFlip`.
- Glasses and Fam skills: `BP_SkillEffect_OpenCenterGlass` and `BP_SkillEffect_OpenGlassAlcohol` (reveal glass contents), `BP_SkillEffect_RemoveGlass`, `BP_SkillEffect_ReverseGlassSelect`, `BP_SkillEffect_SelectGlassTwice`, `BP_SkillEffect_CancelFamSkill` (block Fam's skill).

### Levels (`LV_*`)

The game splits each scene into sublevels for gameplay, lighting, fog, and props:

- Match scene: `LV_Sandbox_MainGame` (persistent level), `LV_Sandbox_MainGame_GamePlay` (match actors), `LV_Sandbox_MainGame_Light_MainGame` and `LV_Sandbox_MainGame_Fog_MainGame` (lighting and fog, which lighting mods target), `LV_Sandbox_MainGame_Env`, `LV_Sandbox_MainGame_Prop`, `LV_Sandbox_MainGame_Sequencer`.
- Bar / search scene: `LV_Sandbox_SearchMode_Fam` and `LV_Sandbox_MainGame_Light_Search`.
- Opening scene: `LV_Sandbox_Opening_Env`, `LV_Sandbox_Opening_Light`, `LV_Sandbox_Opening_Prop`.

### DataTables (`DT_*`) and DataAssets (`DA_*`)

These are cooked data assets you can inspect in FModel and override via an IoStore `.pak`/`.utoc`/`.ucas` mod:

- `DT_PlayerLevelStatus`: table defining player progression/level stats.
- `DT_TargetPreset_Interact`: interaction target presets.
- `DT_StaffRoll` and `DT_StaffRoll_Ending`: credits tables.
- `DA_FamSkillItem_0001` through `DA_FamSkillItem_0019`: data assets defining Fam's skill items and their parameters.

### Media players (`MP_*`)

In-game animations and cutscenes use Unreal Media Players backed by `.mp4` `FileMediaSource` assets:

- `MP_MainGame_Fam_00` and `MP_MainGame_Fam_01`: Fam's table animations during matches.
- `MP_MainGame_Runskill`: skill activation cut-in videos.
- `MP_Boot_Fam`, `MP_Comic_Movie`, `MP_EventScript`, `MP_Logo`: boot, comic, event, and logo video players.

### Confirmed C++ properties and functions

- Hand limit: `BaseHandLimit` sets the base cap; `GetHandLimit` returns the effective cap (`GetBaseHandLimit` + `GetHandLimitBonus`); `Text_HandLimit` is the HUD label showing it.
- Coins: `CurrentCoins` and `MaxCoins` store the player's coins; `GetCoin`, `SetCoin`, and `AddCoin` read or mutate them; `GetRoundCoinGainedMultiplier` and `GetTrickUseCoinCost` control round payouts and trick costs.
- Alcohol: `CurrentAlcohol`, `CurrentAlcoholMax`, `MaxAlcoholMax`, `PersistentAlcoholMaxBonus`, and `PlayerAlcohol` track intoxication and persistent max-alcohol bonuses; `GetAlcohol`, `GetAlcoholMax`, `GetAlcoholPercent`, `GetBaseAlcoholMax`, `SetAlcoholMax`, `SetCurrentAlcohol`, `AddAlcoholMax`, and `AddCurrentAlcohol` read or modify them.
- LP (Life Points) and snapshots: `CurrentLP` and `CurrentMaxLP` track player LP; `SaveSnapshotKeepAlive` and `RetryFromSearchSnapshot` handle retry/snapshot state when moving between search mode and matches.

## 7. Debugging and game updates

- Read `PUKEY_GODDESS_SHOT_TRICK\Binaries\Win64\ue4ss\UE4SS.log` after every launch to check mod load status and Lua errors.
- Each UE4SS Lua mod runs in its own Lua state. Shared libraries must go in `ue4ss/Mods/shared/<LibName>/` and be loaded with `require(...)`.
- Run `.\pukey-mm.exe status` after a Steam update. If the game `.exe` changed, `pukey-mm` prints a warning. If the game crashes after an update, run `.\pukey-mm.exe purge` to return to vanilla until UE4SS or `UE4SS_Signatures` is updated.
