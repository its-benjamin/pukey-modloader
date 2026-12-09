# PUKEY GODDESS SHOT TRICK — Modding Wiki

This guide explains how to create and share mods for **PUKEY GODDESS SHOT TRICK** (Unreal Engine 5.8, internal project `Bacchus`) using **`pukey-mm.exe`** and **`PukeyAPI`**.

---

## 1. How Mods Are Installed (`pukey-mm.exe`)

Players drop extracted mod folders into `mods/` next to `pukey-mm.exe` and run:

```powershell
.\pukey-mm.exe sync --launch
```

`pukey-mm.exe` automatically detects each folder's type and injects it cleanly:

| Mod Type | Required Files | Where `pukey-mm` Injects It |
| :--- | :--- | :--- |
| **UE4SS Framework** | `dwmapi.dll` + `ue4ss/` | `PUKEY_GODDESS_SHOT_TRICK/Binaries/Win64/` |
| **UE4SS Lua Mod** | `Scripts/main.lua` | `PUKEY_GODDESS_SHOT_TRICK/Binaries/Win64/ue4ss/Mods/<ModName>/` |
| **UE4SS C++ Mod** | `dlls/main.dll` | `PUKEY_GODDESS_SHOT_TRICK/Binaries/Win64/ue4ss/Mods/<ModName>/` |
| **IoStore Asset Mod** | `.pak` + `.utoc` + `.ucas` | `PUKEY_GODDESS_SHOT_TRICK/Content/Paks/~mods/` (auto-prefixed `001_..._P`) |
| **Blueprint LogicMod** | `.pak`/`.utoc`/`.ucas` + `ue4sslogicmod.info` | `PUKEY_GODDESS_SHOT_TRICK/Content/Paks/LogicMods/` |
| **INI Tweak** | `Engine.ini` / `GameUserSettings.ini` | `%LOCALAPPDATA%\PUKEY_GODDESS_SHOT_TRICK\Saved\Config\Windows\` |

* **Load order:** Alphabetical by folder name (`00_UE4SS`, `01_PukeyAPI`, `02_MyMod`).
* **Disable without deleting:** Prefix the folder with `_` (e.g., `_02_NoHandLimit`).
* **Clean uninstall:** Run `.\pukey-mm.exe purge`.

---

## 2. Writing a Gameplay Mod with `PukeyAPI`

`01_PukeyAPI` provides a shared, Steamodded-inspired Lua helper so you don't have to write raw UE4SS boilerplate (`ExecuteInGameThread`, `IsValid`, `pcall`, etc.).

### Minimal Example (`mods/02_MyMod/Scripts/main.lua`)

```lua
local function init()
    local Pukey = _G.PukeyAPI
    if not Pukey then return false end

    Pukey.register_mod({
        id = "MyMod",
        name = "My Custom Mod",
        version = "1.0.0",
        author = "YourName",
    })

    -- Example: set unlimited hand limit
    Pukey.set_hand_limit(999, "MyMod")

    -- Example: bind a hotkey safely on the game thread
    Pukey.on_key(Key.F10, function()
        Pukey.log("MyMod", "F10 pressed!")
    end)

    return true
end

if not init() then
    LoopAsync(250, init)
end
```

### `PukeyAPI` Reference

* `Pukey.register_mod({ id, name, version, author })` — Registers your mod in `_G.PukeyAPI.mods`.
* `Pukey.set_hand_limit(limit, mod_id)` — Keeps `BaseHandLimit` set to `limit` across rounds/maps.
* `Pukey.set_property(class_names, prop_name, value, mod_id)` — Safely patches any reflected `UProperty` across candidate classes.
* `Pukey.on_tick(interval_ms, fn)` — Runs `fn` periodically on the Unreal game thread.
* `Pukey.on_key(key, fn)` — Registers a hotkey callback on the Unreal game thread.
* `Pukey.log(mod_id, message)` — Prints a formatted line to `UE4SS.log`.

---

## 3. Discovered Game Classes & Symbols

Confirmed from the game's UE 5.8 binaries and `.utoc` asset index:

### Core Gameplay Blueprints
* `BP_Drinker_Player` — Player drinker state
* `BP_MainGameDirector` — Main game flow & round director
* `BP_GameMode_MainGame` / `BP_PlayerController_MainGame` — Core mode & controller
* `BP_SkillCard` / `BP_SkillCardPlacementHandler` — Skill cards & hand placement
* `BP_SkillItem` / `BP_SkillItemPlacementHandler` — Skill items
* `BP_DrinkPlacementHandler` / `BP_GrassPlacementHandler` — Table drinks & glasses

### Skill Effect Blueprints (`BP_SkillEffect_*`)
Examples of card/skill effect classes you can inspect or hook:
* `BP_SkillEffect_AddDrawCard`, `BP_SkillEffect_AddDrawCardByAlcoh`, `BP_SkillEffect_ClearCards`
* `BP_SkillEffect_AddAlcoholMax`, `BP_SkillEffect_AddAlcoholToPlayer`, `BP_SkillEffect_SetCurrentAlcoholPlayer`
* `BP_SkillEffect_AddCoin`, `BP_SkillEffect_MultiplyCoin`, `BP_SkillEffect_FixCoinFlipResult`
* `BP_SkillEffect_CancelFamSkill`, `BP_SkillEffect_Tolerance`

### Confirmed C++ Reflection Symbols
* `BaseHandLimit` (numeric `UProperty`)
* `GetBaseHandLimit`, `GetHandLimit`, `GetHandLimitBonus` (`UFunction`s)
* `Text_HandLimit` (UI text widget)

---

## 4. Asset Replacement Mods (IoStore `~mods`)

This game uses **UE5 IoStore** (`global.ucas`/`.utoc` + `PUKEY_GODDESS_SHOT_TRICK-Windows.pak`/`.utoc`/`.ucas`) with **no `.sig` file**.

* Standalone `.pak` files are ignored for cooked assets.
* Pack replacement textures, flipbooks, audio, materials, or UI as an **IoStore triad** (`.pak` + `.utoc` + `.ucas`) using UE 5.8's `IoStore` / **Retoc** / **UnrealReZen**.
* Put the three files in `mods/05_MyAssetMod/` and run `pukey-mm.exe sync`.

---

## 5. Safety & Troubleshooting Rules

1. **Never hook `PlayerController:ClientRestart`:** Known crash path in UE 5.8 Shipping builds (keep UE4SS's `CheatManagerEnablerMod`, `ConsoleCommandsMod`, and `ConsoleEnablerMod` disabled in `mods.txt`).
2. **Always mutate on the game thread:** Use `Pukey.on_game_thread(...)`, `Pukey.on_tick(...)`, or `Pukey.on_key(...)`.
3. **Check logs:** UE4SS writes all `print()` output to:
   `PUKEY_GODDESS_SHOT_TRICK\Binaries\Win64\ue4ss\UE4SS.log`
