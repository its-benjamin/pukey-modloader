-- 02_NoHandLimit: Sets the card hand limit (BaseHandLimit) to 999 using PukeyAPI.
local Pukey = require("PukeyAPI")

Pukey.register_mod({
    id = "NoHandLimit",
    name = "No Hand Limit",
    version = "1.0.0",
    author = "Community",
})

Pukey.set_hand_limit(999, "NoHandLimit")

Pukey.on_key(Key.F10, function()
    Pukey.reset_cache()
    Pukey.log("NoHandLimit", "Manual rescan triggered (F10).")
end)
