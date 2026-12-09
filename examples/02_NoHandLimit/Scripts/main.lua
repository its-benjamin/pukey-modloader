-- Sets the card hand limit to 999.
-- Copy this folder into mods/ and run: pukey-mm.exe sync
local Pukey = require("PukeyAPI")

Pukey.register_mod({
    id = "NoHandLimit",
    name = "No Hand Limit",
    version = "1.0.0",
    author = "Community",
})

Pukey.set_hand_limit(999, "NoHandLimit")
