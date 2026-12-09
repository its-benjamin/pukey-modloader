-- Live stat logger (F5) + Sobriety Lock toggle (F7).
-- Copy this folder into mods/ and run: pukey-mm.exe sync
local Pukey = require("PukeyAPI")

Pukey.register_mod({
    id = "GameplayHooks",
    name = "Gameplay Hooks",
    version = "1.0.0",
    author = "Community",
})

local sobriety_lock = false

Pukey.on_key(Key.F5, function()
    Pukey.log("GameplayHooks", string.format(
        "LP: %s/%s | Alcohol: %s/%s | Coins: %s | HandLimit: %s",
        tostring(Pukey.get_lp()), tostring(Pukey.get_max_lp()),
        tostring(Pukey.get_alcohol()), tostring(Pukey.get_alcohol_max()),
        tostring(Pukey.get_coins()), tostring(Pukey.get_hand_limit())
    ))
end)

Pukey.on_key(Key.F7, function()
    sobriety_lock = not sobriety_lock
    Pukey.log("GameplayHooks", "Sobriety Lock: " .. (sobriety_lock and "ON" or "OFF"))
end)

Pukey.on_tick(500, function()
    if sobriety_lock then
        Pukey.set_alcohol(0, "GameplayHooks")
    end
end, "GameplayHooks")
