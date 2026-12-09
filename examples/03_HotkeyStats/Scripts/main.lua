-- Press F6 for 999 max alcohol, or F8 for 9999 coins.
-- Copy this folder into mods/ and run: pukey-mm.exe sync
local Pukey = require("PukeyAPI")

Pukey.register_mod({
    id = "HotkeyStats",
    name = "Hotkey Stats",
    version = "1.0.0",
    author = "Community",
})

Pukey.on_key(Key.F6, function()
    Pukey.set_alcohol_max(999, "HotkeyStats")
end)

Pukey.on_key(Key.F8, function()
    Pukey.set_coins(9999, "HotkeyStats")
end)
