# PUKEY GODDESS SHOT TRICK Modding Wiki

Reference for creating mods for PUKEY GODDESS SHOT TRICK (internal project name `Bacchus`) with `pukey-mm.exe` and `PukeyAPI`.

## Mod layout

Put extracted mod folders inside `mods/` next to `pukey-mm.exe`, then run `.\pukey-mm.exe sync`. Each folder is routed by its contents:

| Mod type | Expected files | Target path |
| :--- | :--- | :--- |
| UE4SS framework | `dwmapi.dll` + `ue4ss/` | `PUKEY_GODDESS_SHOT_TRICK/Binaries/Win64/` |
| UE4SS Lua mod | `Scripts/main.lua` | `PUKEY_GODDESS_SHOT_TRICK/Binaries/Win64/ue4ss/Mods/<ModName>/` |
| UE4SS C++ mod | `dlls/main.dll` | `PUKEY_GODDESS_SHOT_TRICK/Binaries/Win64/ue4ss/Mods/<ModName>/` |
| UE4SS signatures | `UE4SS_Signatures/*.lua` | `PUKEY_GODDESS_SHOT_TRICK/Binaries/Win64/ue4ss/UE4SS_Signatures/` |
| Asset mod | `.pak` + `.utoc` + `.ucas` | `PUKEY_GODDESS_SHOT_TRICK/Content/Paks/~mods/` (prefixed `001_..._P`) |
| Blueprint LogicMod | `.pak`/`.utoc`/`.ucas` + `ue4sslogicmod.info` | `PUKEY_GODDESS_SHOT_TRICK/Content/Paks/LogicMods/` |
| INI tweak | `Engine.ini` or `GameUserSettings.ini` | `%LOCALAPPDATA%\PUKEY_GODDESS_SHOT_TRICK\Saved\Config\Windows\` |

Folders load in alphabetical order (`00_UE4SS`, `02_MyMod`). Prefix a folder with `_` to disable it without deleting it. Run `.\pukey-mm.exe purge` to remove all deployed files and roll back managed INI blocks.

## Writing a Lua mod with PukeyAPI

Copy `pukey_api/PukeyAPI.lua` into `mods/00_UE4SS/ue4ss/Mods/shared/PukeyAPI/PukeyAPI.lua` so any Lua mod can load it with `require("PukeyAPI")`.

Example (`mods/02_MyMod/Scripts/main.lua`):

```lua
local Pukey = require("PukeyAPI")

Pukey.register_mod({
    id = "MyMod",
    name = "My Mod",
    version = "0.1.0",
    author = "YourName",
})

Pukey.set_hand_limit(999, "MyMod")

Pukey.on_key(Key.F10, function()
    Pukey.log("MyMod", "F10 pressed")
end)
```

### PukeyAPI functions

- `Pukey.register_mod({ id, name, version, author })`: registers your mod in `Pukey.mods`.
- `Pukey.set_hand_limit(limit, mod_id)`: keeps `BaseHandLimit` set to `limit` across rounds and maps.
- `Pukey.set_property(class_names, prop_name, value, mod_id)`: writes a reflected `UProperty` on matching live objects.
- `Pukey.load_texture(abs_image_path, mod_id)`: imports a PNG/JPG/WebP file as a `UTexture2D` and pins a reference so UE does not garbage-collect it.
- `Pukey.on_tick(interval_ms, fn, mod_id)`: runs `fn` on the game thread every `interval_ms` and auto-disables after 5 consecutive errors.
- `Pukey.on_key(key, fn)`: binds a hotkey on the game thread.
- `Pukey.log(mod_id, message)`: writes a formatted line to `UE4SS.log`.

## Known game classes and symbols

Core gameplay Blueprints:
- `BP_Drinker_Player`, `BP_MainGameDirector`
- `BP_GameMode_MainGame`, `BP_PlayerController_MainGame`
- `BP_SkillCard`, `BP_SkillCardPlacementHandler`
- `BP_SkillItem`, `BP_SkillItemPlacementHandler`
- `BP_DrinkPlacementHandler`, `BP_GrassPlacementHandler`

Skill effect Blueprints (`BP_SkillEffect_*`):
- Cards: `BP_SkillEffect_AddDrawCard`, `BP_SkillEffect_AddDrawCardByAlcoh`, `BP_SkillEffect_ClearCards`
- Alcohol: `BP_SkillEffect_AddAlcoholMax`, `BP_SkillEffect_AddAlcoholToPlayer`, `BP_SkillEffect_SetCurrentAlcoholPlayer`
- Coins: `BP_SkillEffect_AddCoin`, `BP_SkillEffect_MultiplyCoin`, `BP_SkillEffect_FixCoinFlipResult`
- Other: `BP_SkillEffect_CancelFamSkill`, `BP_SkillEffect_Tolerance`

Confirmed C++ properties and functions:
- Hand limit: `BaseHandLimit`, `GetBaseHandLimit`, `GetHandLimit`, `GetHandLimitBonus`, `Text_HandLimit`
- Coins: `CurrentCoins`, `MaxCoins`, `GetCoin`, `SetCoin`, `AddCoin`
- Alcohol: `CurrentAlcohol`, `CurrentAlcoholMax`, `GetAlcohol`, `GetAlcoholMax`, `SetAlcoholMax`, `SetCurrentAlcohol`

## Asset replacement mods

The game ships with IoStore containers (`global.ucas`/`.utoc` and `PUKEY_GODDESS_SHOT_TRICK-Windows.pak`/`.utoc`/`.ucas`) and no `.sig` file. Standalone `.pak` files are ignored for cooked assets. Pack replacement textures, flipbooks, audio, materials, or UI as a `.pak` + `.utoc` + `.ucas` triad (with Retoc or UnrealReZen), drop the three files in `mods/05_MyAssets/`, and run `pukey-mm.exe sync`.

## Troubleshooting

- Do not hook `PlayerController:ClientRestart`. Keep UE4SS's `CheatManagerEnablerMod`, `ConsoleCommandsMod`, and `ConsoleEnablerMod` set to `0` in `ue4ss/Mods/mods.txt`.
- Run all engine mutations on the game thread (`Pukey.on_game_thread`, `Pukey.on_tick`, or `Pukey.on_key`).
- Check `PUKEY_GODDESS_SHOT_TRICK\Binaries\Win64\ue4ss\UE4SS.log` for Lua output and errors.
