-- SPDX-License-Identifier: GPL-3.0-or-later
-- NVForever 0.10.2 / Code Mod API 0.2.
local PLAYER = 0x14
local EXTENDED = UF_EXTENDED == true
local T = assert(UF_TELEMETRY, "telemetry.luau must load first")
local P = assert(UF_PRESENTATION, "presentation.luau must load first")
local settings, pending = nil, true
local AMBER = { r = 1, g = 0.714, b = 0.259 }
local handles, last = {}, {}
local frames, warned, retired, cleanup = 0, false, false, false

local function finite(n)
    return type(n) == "number" and n == n and math.abs(n) < math.huge
end

local function release(key)
    local h = handles[key]
    if not h then return true end
    local ok, result, err = pcall(mod_scope.release_handle, h)
    if ok and (result or (type(err) == "table" and err.code == "not-found")) then
        handles[key], last[key] = nil, nil
        return true
    end
    return false
end

local function release_all()
    local success = true
    for key in pairs(handles) do
        if not release(key) then success = false end
    end
    cleanup = not success
    return success
end

local function fail(message)
    release_all()
    if not warned then
        log.warn("unfiltered-hud: " .. message .. "; native HUD untouched")
        warned = true
    end
end

local function text(key, x, value)
    if not value then return release(key) end
    if last[key] == value then return true end
    local spec = {
        x = x, y = settings.y, text = value, font_size = 18 * settings.scale,
        color = {r=AMBER.r, g=AMBER.g, b=AMBER.b, a=settings.opacity},
        align = "left", shadow = true, z_order = 21,
    }
    local h = handles[key]
    if h then
        if not hud_overlay.update_text(h, spec) then return false end
    else
        h = hud_overlay.draw_text(spec)
        if not h then return false end
        handles[key] = h
    end
    last[key] = value
    return true
end

-- Only these literal read queries are used. NVForever gates script.call behind
-- game.write even for queries; the default manifest does NOT grant that capability.
local READ_QUERIES = {GetPermanentActorValue=true,
    GetWeaponHealthPerc=true, IsWeaponSkillType=true}
local function query(name, args)
    if not EXTENDED or not READ_QUERIES[name] then return nil end
    local ok, value = pcall(script.call, name, PLAYER, args or {})
    if ok then return value end
    return nil
end

local function number(n)
    return string.format(math.abs(n) < 100000 and "%.0f" or "%.3g", n)
end

local function vital(av, label)
    if not settings.vitals then return nil end
    local current = actors.get_av(PLAYER, av)
    if not finite(current) then return nil end
    local reference, kind = query("GetPermanentActorValue", {av}), "PERM"
    if not finite(reference) or reference <= 0 then
        reference, kind = actors.get_base_av(PLAYER, av), "BASE"
    end
    local value = label .. " " .. number(current)
    if finite(reference) and reference > 0 then
        return value .. "/" .. number(reference) .. " " .. kind
    end
    return value
end

local function update()
    if retired then return end
    if cleanup and not release_all() then return end
    if pending then
        if not release_all() then return end
        settings = P.settings(config)
        pending = false
    end
    if not settings.enabled or actors.is_dead(PLAYER) then release_all(); return end
    local hp = vital("Health", "HP")
    local ap = vital("ActionPoints", "AP")
    local condition = EXTENDED and settings.weapon and T.weapon_condition(query) or nil
    local cnd = condition and string.format("CND %.0f%%", condition)
    local right = 1 - settings.margin
    if not (text("hp", settings.margin, hp)
        and text("cnd", right - 0.20 * settings.scale, cnd)
        and text("ap", right - 0.11 * settings.scale, ap)) then
        fail("overlay command rejected")
        return
    end
    warned = false
end

local function safe_update()
    local ok, err = pcall(update)
    if not ok then fail("update error: " .. tostring(err)) end
end

function on_init()
    events.subscribe("tick")
    events.subscribe("game-loaded")
    events.subscribe("new-game")
    log.info("Unfiltered Immersive HUD 0.5.1 candidate: flat readouts; API 0.2; extended=" .. tostring(EXTENDED))
    safe_update()
end

function on_event(kind, _data)
    if kind == "game-loaded" or kind == "new-game" then
        release_all()
        frames = 0
        safe_update()
    elseif kind == "tick" then
        frames = frames + 1
        if frames % 4 == 0 then safe_update() end
    end
end

function on_config_changed(_key)
    pending = true -- rebuild only on next tick, no host mutations in callback
end

function on_shutdown()
    retired = true
    release_all()
end
