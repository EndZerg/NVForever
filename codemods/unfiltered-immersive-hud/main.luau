-- SPDX-License-Identifier: GPL-3.0-or-later
-- NVForever 0.10.2 / Code Mod API 0.2. Diagnostic overlay, not a replacement.
local PLAYER = 0x14
local EXTENDED = UF_EXTENDED == true
local SLICES = 24
local WIDTH, SLOPE = 0.23, 0.036
local AMBER = { r = 1, g = 0.741, b = 0.314, a = 1 }
local RED = { r = 0.88, g = 0.24, b = 0.19, a = 1 }
local BG = { r = 0.13, g = 0.10, b = 0.06, a = 0.85 }
local CLEAR = { r = 0, g = 0, b = 0, a = 0 }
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

local function upsert(key, spec, draw, update, stamp)
    local h = handles[key]
    if h and last[key] == stamp then return true end
    if h then
        if not update(h, spec) then return false end
    else
        h = draw(spec)
        if not h then return false end
        handles[key] = h
    end
    last[key] = stamp
    return true
end

local function text(key, x, y, value, align)
    return upsert(key, {
        x = x, y = y, text = value, font_size = 16,
        color = AMBER, align = align, shadow = true, z_order = 21,
    }, hud_overlay.draw_text, hud_overlay.update_text, value)
end

local function bar(key, y, amount, reference, color)
    local fill = math.max(0, math.min(1, amount / reference))
    -- Stair-step slant, not a rotated or perspective-transformed widget.
    for i = 0, SLICES - 1 do
        local fraction = math.max(0, math.min(1, fill * SLICES - i))
        if not upsert(key .. i, {
            x = 0.035 + WIDTH * i / SLICES,
            y = y - SLOPE * i / (SLICES - 1),
            w = WIDTH / SLICES, h = 0.014,
            value = fraction, fill = color, bg = BG, border_color = CLEAR,
            z_order = 20,
        }, hud_overlay.draw_bar, hud_overlay.update_bar, fraction) then
            return false
        end
    end
    return true
end

-- Only these literal read queries are used. NVForever gates script.call behind
-- game.write even for queries; the default manifest does NOT grant that capability.
local function query(name, subject, args)
    if not EXTENDED then return nil end
    local ok, value = pcall(script.call, name, subject, args)
    if ok then return value end
    return nil
end

local function pool(av, code)
    local current = actors.get_av(PLAYER, av)
    local base = actors.get_base_av(PLAYER, av)
    if not finite(current) or not finite(base) or base <= 0 then return nil end
    local mod = query("GetActorValueModifier", PLAYER, {code, 3})
    if finite(mod) and finite(base + mod) and base + mod > 0 then
        return current, base + mod, "calc"
    end
    return current, base, "base"
end

local function ammo()
    if not EXTENDED then return true end
    local form = query("GetPlayerCurrentAmmo", nil, {})
    if type(form) ~= "table" or not finite(form.form) or form.form <= 0
        or form.form % 1 ~= 0 or form.form > 4294967295 then
        return release("ammo") and release("cnd")
    end
    local rounds = query("GetPlayerCurrentAmmoRounds", nil, {})
    local count = inventory.count(PLAYER, form.form)
    if not finite(rounds) or rounds < 0 or rounds % 1 ~= 0
        or not finite(count) or count < 0 or count % 1 ~= 0 then
        return release("ammo") and release("cnd")
    end
    -- Raw magazine and inventory count; not reserve (recharging/throwables differ).
    if not text("ammo", 0.965, 0.69, string.format("MAG %.0f  |  INV %.0f", rounds, count), "right") then
        return false
    end
    local cnd = query("GetWeaponHealthPerc", PLAYER, {})
    if finite(cnd) and cnd >= 0 and cnd <= 100 then
        return text("cnd", 0.965, 0.73, string.format("CND %.0f%%", cnd), "right")
    end
    return release("cnd")
end

local function update()
    if retired then return end
    if cleanup and not release_all() then return end
    if actors.is_dead(PLAYER) then release_all(); return end
    local hp, hp_ref, hp_kind = pool("Health", 16)
    local ap, ap_ref, ap_kind = pool("ActionPoints", 12)
    if hp == nil or ap == nil then fail("actor data unavailable"); return end
    -- AP is raw actor value, not net of VATS reservations.
    if not (text("hp_label", 0.035, 0.63, string.format("HP %.0f (%s %.0f)", hp, hp_kind, hp_ref), "left")
        and bar("hp", 0.70, hp, hp_ref, RED)
        and text("ap_label", 0.035, 0.73, string.format("AP %.0f (%s %.0f)", ap, ap_kind, ap_ref), "left")
        and bar("ap", 0.80, ap, ap_ref, AMBER)
        and ammo()) then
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
    log.info("Unfiltered Immersive HUD 0.2.0: diagnostic; extended=" .. tostring(EXTENDED))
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

function on_shutdown()
    retired = true
    release_all()
end
