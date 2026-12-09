-- PukeyAPI: Shared Steamodded-inspired Lua helper framework for PUKEY GODDESS SHOT TRICK (UE5.8 / UE4SS).
-- Any mod can use `_G.PukeyAPI` once `01_PukeyAPI` is enabled.

local PukeyAPI = {
    VERSION = "0.1.0",
    mods = {},
    _patched_cache = {},
}

local DEFAULT_HAND_CLASSES = {
    "BP_Drinker_Player_C",
    "BP_MainGameDirector_C",
    "BP_SkillCardPlacementHandler_C",
    "BP_GameMode_MainGame_C",
    "BP_PlayerController_MainGame_C",
    "Actor",
    "ActorComponent",
    "GameInstance",
    "Subsystem",
}

function PukeyAPI.log(mod_id, msg)
    print(string.format("[%s] %s\n", mod_id or "PukeyAPI", tostring(msg)))
end

--- Register a mod in the shared registry (like SMODS).
function PukeyAPI.register_mod(meta)
    assert(type(meta) == "table" and meta.id, "PukeyAPI.register_mod requires { id = '...' }")
    PukeyAPI.mods[meta.id] = {
        id = meta.id,
        name = meta.name or meta.id,
        version = meta.version or "0.1.0",
        author = meta.author or "Unknown",
    }
    PukeyAPI.log("PukeyAPI", string.format("Registered mod: %s v%s by %s", meta.name or meta.id, meta.version or "0.1.0", meta.author or "Unknown"))
end

--- Run a callback safely on the Unreal Engine game thread.
function PukeyAPI.on_game_thread(fn)
    ExecuteInGameThread(function()
        local ok, err = pcall(fn)
        if not ok then
            PukeyAPI.log("PukeyAPI", "Game-thread error: " .. tostring(err))
        end
    end)
end

--- Register a periodic game-thread callback with automatic fail-safe.
--- If the callback throws 5 consecutive errors (e.g. after a game update), it disables itself cleanly.
function PukeyAPI.on_tick(interval_ms, fn, mod_id)
    local consecutive_errors = 0
    local disabled = false
    LoopAsync(interval_ms, function()
        if disabled then
            return true
        end
        ExecuteInGameThread(function()
            local ok, err = pcall(fn)
            if ok then
                consecutive_errors = 0
            else
                consecutive_errors = consecutive_errors + 1
                PukeyAPI.log(mod_id or "PukeyAPI", "Tick error (" .. consecutive_errors .. "/5): " .. tostring(err))
                if consecutive_errors >= 5 then
                    disabled = true
                    PukeyAPI.log(mod_id or "PukeyAPI", "Auto-disabled failing tick hook to protect game stability.")
                end
            end
        end)
        return disabled
    end)
end

--- Register a hotkey callback safely on the game thread.
function PukeyAPI.on_key(key, fn)
    RegisterKeyBind(key, function()
        PukeyAPI.on_game_thread(fn)
    end)
end

--- Safely set a numeric/boolean/string UProperty on all valid instances of candidate classes.
--- Returns the number of objects updated.
function PukeyAPI.set_property(class_names, prop_name, value, mod_id)
    local updated = 0
    for _, class_name in ipairs(class_names) do
        local ok_find, objects = pcall(FindAllOf, class_name)
        if ok_find and objects ~= nil then
            for _, obj in ipairs(objects) do
                if obj ~= nil and obj:IsValid() then
                    local ok_read, current = pcall(function()
                        return obj[prop_name]
                    end)
                    if ok_read and current ~= nil and type(current) == type(value) then
                        if current ~= value then
                            local ok_write = pcall(function()
                                obj[prop_name] = value
                            end)
                            if ok_write then
                                updated = updated + 1
                                local key = tostring(obj:GetAddress()) .. ":" .. prop_name
                                if not PukeyAPI._patched_cache[key] then
                                    PukeyAPI._patched_cache[key] = true
                                    local full_name = class_name
                                    pcall(function() full_name = obj:GetFullName() end)
                                    PukeyAPI.log(
                                        mod_id or "PukeyAPI",
                                        string.format("Patched %s.%s: %s -> %s", full_name, prop_name, tostring(current), tostring(value))
                                    )
                                end
                            end
                        end
                    end
                end
            end
        end
        if updated > 0 then
            break
        end
    end
    return updated
end

--- High-level helper: keep BaseHandLimit set to `limit` across rounds/maps.
function PukeyAPI.set_hand_limit(limit, mod_id)
    PukeyAPI.on_tick(1000, function()
        PukeyAPI.set_property(DEFAULT_HAND_CLASSES, "BaseHandLimit", limit, mod_id or "PukeyAPI")
    end)
end

--- Load a PNG/JPG/WebP image from disk as a Texture2D and keep a strong reference so UE doesn't GC it.
--- Returns the UTexture2D object or nil on failure.
function PukeyAPI.load_texture(abs_image_path, mod_id)
    local kismet = StaticFindObject("/Script/Engine.Default__KismetRenderingLibrary")
    if not kismet or not kismet:IsValid() then
        PukeyAPI.log(mod_id or "PukeyAPI", "KismetRenderingLibrary not available yet.")
        return nil
    end
    local world = FindFirstOf("World")
    if not world or not world:IsValid() then
        return nil
    end
    local ok, tex = pcall(function()
        return kismet:ImportFileAsTexture2D(world, abs_image_path)
    end)
    if ok and tex and tex:IsValid() then
        PukeyAPI._pinned_textures = PukeyAPI._pinned_textures or {}
        PukeyAPI._pinned_textures[abs_image_path] = tex
        return tex
    end
    return nil
end

--- Clear the log-deduplication cache (useful on manual hotkey rescans).
function PukeyAPI.reset_cache()
    PukeyAPI._patched_cache = {}
end

--- Return the first valid live object matching any class in `class_names`.
function PukeyAPI.find_first(class_names)
    for _, cls in ipairs(class_names) do
        local ok, objs = pcall(FindAllOf, cls)
        if ok and objs then
            for _, obj in ipairs(objs) do
                if obj and obj:IsValid() then
                    return obj
                end
            end
        end
    end
    return nil
end

--- Read a numeric property from the first valid object that exposes it.
function PukeyAPI.get_property(class_names, prop_name)
    for _, cls in ipairs(class_names) do
        local ok, objs = pcall(FindAllOf, cls)
        if ok and objs then
            for _, obj in ipairs(objs) do
                if obj and obj:IsValid() then
                    local ok_v, val = pcall(function() return obj[prop_name] end)
                    if ok_v and val ~= nil then
                        return val
                    end
                end
            end
        end
    end
    return nil
end

--- Safely register a UE4SS UFunction hook without crashing if the symbol is missing.
function PukeyAPI.hook_function(ufunc_path, callback, mod_id)
    local ok, err = pcall(function()
        RegisterHook(ufunc_path, function(self, ...)
            local cb_ok, cb_err = pcall(callback, self, ...)
            if not cb_ok then
                PukeyAPI.log(mod_id or "PukeyAPI", "Hook error in " .. ufunc_path .. ": " .. tostring(cb_err))
            end
        end)
    end)
    if not ok then
        PukeyAPI.log(mod_id or "PukeyAPI", "Could not hook " .. ufunc_path .. ": " .. tostring(err))
        return false
    end
    PukeyAPI.log(mod_id or "PukeyAPI", "Hooked " .. ufunc_path)
    return true
end

-- High-level player stat helpers
function PukeyAPI.get_hand_limit()
    return PukeyAPI.get_property(DEFAULT_HAND_CLASSES, "BaseHandLimit")
end

function PukeyAPI.get_coins()
    return PukeyAPI.get_property(DEFAULT_HAND_CLASSES, "CurrentCoins")
end

function PukeyAPI.set_coins(amount, mod_id)
    return PukeyAPI.set_property(DEFAULT_HAND_CLASSES, "CurrentCoins", amount, mod_id)
end

function PukeyAPI.add_coins(delta, mod_id)
    local cur = PukeyAPI.get_coins()
    if type(cur) == "number" then
        return PukeyAPI.set_coins(cur + delta, mod_id)
    end
    return 0
end

function PukeyAPI.get_alcohol()
    return PukeyAPI.get_property(DEFAULT_HAND_CLASSES, "CurrentAlcohol")
end

function PukeyAPI.set_alcohol(amount, mod_id)
    return PukeyAPI.set_property(DEFAULT_HAND_CLASSES, "CurrentAlcohol", amount, mod_id)
end

function PukeyAPI.get_alcohol_max()
    return PukeyAPI.get_property(DEFAULT_HAND_CLASSES, "CurrentAlcoholMax")
end

function PukeyAPI.set_alcohol_max(amount, mod_id)
    return PukeyAPI.set_property(DEFAULT_HAND_CLASSES, "CurrentAlcoholMax", amount, mod_id)
end

function PukeyAPI.get_lp()
    return PukeyAPI.get_property(DEFAULT_HAND_CLASSES, "CurrentLP")
end

function PukeyAPI.set_lp(amount, mod_id)
    return PukeyAPI.set_property(DEFAULT_HAND_CLASSES, "CurrentLP", amount, mod_id)
end

function PukeyAPI.get_max_lp()
    return PukeyAPI.get_property(DEFAULT_HAND_CLASSES, "CurrentMaxLP")
end

function PukeyAPI.set_max_lp(amount, mod_id)
    return PukeyAPI.set_property(DEFAULT_HAND_CLASSES, "CurrentMaxLP", amount, mod_id)
end

_G.PukeyAPI = PukeyAPI
return PukeyAPI
