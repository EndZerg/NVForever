-- SPDX-License-Identifier: GPL-3.0-or-later
-- Target: NVForever v0.10.2 / Code Mod API 0.2 only.
-- Alpha overlay, not a native HUD replacement. Never changes game state.
local PLAYER = 0x14
local AMBER = { r = 1.0, g = 0.741, b = 0.314, a = 1.0 }
local RED = { r = 0.88, g = 0.24, b = 0.19, a = 1.0 }
local BG = { r = 0.13, g = 0.10, b = 0.06, a = 0.85 }
local BORDER = { r = 0.43, g = 0.31, b = 0.14, a = 0.85 }
local handles = {}
local last = {}
local frames = 0
local warned = false
local retired = false

local function finite(n)
    return type(n) == "number" and n == n and math.abs(n) < math.huge
end

local function release_all()
    for key, handle in pairs(handles) do
        -- The host also retires all handles on unload/reload.
        mod_scope.release_handle(handle)
        handles[key] = nil
    end
    last = {}
end

local function failed(message)
    release_all()
    if not warned then
        log.warn("unfiltered-hud: " .. message .. "; native HUD untouched")
        warned = true
    end
end

local function upsert(key, spec, draw, update, stamp)
    local handle = handles[key]
    if handle and last[key] == stamp then
        return true
    end
    if handle then
        local ok = update(handle, spec)
        if ok then
            last[key] = stamp
            return true
        end
        -- Never create a replacement while ownership of the old handle is unknown.
        return false
    end
    local h = draw(spec)
    if not h then
        return false
    end
    handles[key] = h
    last[key] = stamp
    return true
end

local function text(key, x, y, value, align)
    return upsert(key, {
        x = x, y = y, text = value, font_size = 16.0,
        color = AMBER, align = align, shadow = true, z_order = 21,
    }, hud_overlay.draw_text, hud_overlay.update_text, value)
end

local function bar(key, y, amount, reference, color)
    local fraction = math.max(0, math.min(1, amount / reference))
    return upsert(key, {
        x = 0.035, y = y, w = 0.23, h = 0.013,
        value = fraction, fill = color, bg = BG, border_color = BORDER,
        z_order = 20,
    }, hud_overlay.draw_bar, hud_overlay.update_bar, fraction)
end

local function update()
    if retired then return end
    -- Both bases are diagnostic references, not guaranteed effective maxima.
    -- Tagged functions/actor.rs includes base overrides, permanent and temporary modifiers.
    local hp = actors.get_av(PLAYER, "Health")
    local hp_base = actors.get_base_av(PLAYER, "Health")
    local ap = actors.get_av(PLAYER, "ActionPoints")
    local ap_base = actors.get_base_av(PLAYER, "ActionPoints")
    if not finite(hp) or not finite(hp_base) or hp_base <= 0
        or not finite(ap) or not finite(ap_base) or ap_base <= 0 then
        failed("actor data unavailable")
        return
    end
    -- Do not duplicate the original lower-left block during the diagnostic stage.
    -- Coordinates are provisional, above the stock HUD.
    local hp_label = string.format("HP  %.0f (base %.0f)", hp, hp_base)
    local ap_label = string.format("AP  %.0f (base %.0f)", ap, ap_base)
    if not (text("hp_label", 0.035, 0.69, hp_label, "left")
        and bar("hp_bar", 0.722, hp, hp_base, RED)
        and text("ap_label", 0.035, 0.75, ap_label, "left")
        and bar("ap_bar", 0.782, ap, ap_base, AMBER)) then
        failed("overlay command rejected")
        return
    end
    warned = false
end

local function safe_update()
    local ok, err = pcall(update)
    if not ok then
        failed("update error: " .. tostring(err))
    end
end

function on_init()
    events.subscribe("tick")
    events.subscribe("game-loaded")
    events.subscribe("new-game")
    log.info("Unfiltered Immersive HUD 0.1.0: diagnostic overlay; native HUD retained")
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
