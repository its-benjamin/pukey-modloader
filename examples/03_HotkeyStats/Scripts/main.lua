-- Press F6 to set max alcohol to 999, or F8 to set coins to 9999.
-- Copy this folder into mods/ and run: pukey-mm.exe sync
local Pukey = require("PukeyAPI")

Pukey.register_mod({
    id = "HotkeyStats",
    name = "Hotkey Stats",
    version = "1.0.0",
    author = "Community",
})

local TARGETS = {
    "BP_Drinker_Player_C",
    "BP_MainGameDirector_C",
    "GameInstance",
    "Actor",
}

Pukey.on_key(Key.F6, function()
    Pukey.set_property(TARGETS, "CurrentAlcoholMax", 999, "HotkeyStats")
end)

Pukey.on_key(Key.F8, function()
    Pukey.set_property(TARGETS, "CurrentCoins", 9999, "HotkeyStats")
end)
