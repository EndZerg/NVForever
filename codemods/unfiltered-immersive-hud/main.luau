-- SPDX-License-Identifier: GPL-3.0-or-later
-- NVForever 0.10.2 / Code Mod API 0.2. Diagnostic overlay, not a replacement.
local PLAYER = 0x14
local EXTENDED = UF_EXTENDED == true
local T = assert(UF_TELEMETRY, "telemetry.luau must load first")
local P = assert(UF_PRESENTATION, "presentation.luau must load first")
local D = assert(UF_DIGITS, "digits.luau must load first")
local settings, pending, animated = nil, true, {}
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
    if success then animated = {} end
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

local function plain_text(key, x, y, value, align)
    return upsert(key, {
        x = x, y = y, text = value, font_size = 16*settings.scale,
        color = P.tint(AMBER, settings.opacity), align = align, shadow = true, z_order = 21,
    }, hud_overlay.draw_text, hud_overlay.update_text, string.format("%.6f:%.6f:%s:%s", x, y, align, value))
end

local function clear_group(prefix)
    local success = true
    for key in pairs(handles) do
        if key:sub(1,#prefix) == prefix and not release(key) then success = false end
    end
    animated[prefix] = nil
    return success
end

local function put_part(key,p)
    local stamp=string.format("%.6f:%.6f:%.6f:%.6f:%.3f:%s:%s",p.x,p.y,p.w,p.h,p.font,p.asset or "",p.text or "")
    if handles[key] and last[key]==stamp then return true end
    if not release(key) then return false end
    local h
    if p.asset then
        h=hud_overlay.draw_icon({asset=p.asset,x=p.x,y=p.y,w=p.w,h=p.h,
            tint=P.tint(AMBER,settings.opacity),z_order=21})
    else
        h=hud_overlay.draw_text({x=p.x,y=p.y,text=p.text,font_size=p.font,
            color=P.tint(AMBER,settings.opacity),align="left",shadow=true,z_order=21})
    end
    if not h then return false end
    handles[key],last[key]=h,stamp
    return true
end

local function text(key,x,y,value,align)
    if D.active(settings) then
        return D.render(key,value,x,y,align,settings,put_part,release)
    end
    if value==nil then return release(key) end
    return plain_text(key,x,y,value,align)
end

local function bar(key, y, amount, reference, color, right)
    local SLICES = D.active(settings) and D.SLICES or 24
    local fill = P.approach(animated[key], amount/reference, settings)
    animated[key] = fill
    for i = 0, SLICES - 1 do
        local fraction = math.max(0, math.min(1, fill * SLICES - i))
        local x, sy, w, h = P.strip(settings, i, SLICES, y, right)
        if not upsert(key .. i, {
            x=x, y=sy, w=w, h=h, value=fraction,
            fill=P.tint(color,settings.opacity), bg=P.tint(BG,settings.opacity), border_color=CLEAR,
            z_order=20,
        }, hud_overlay.draw_bar, hud_overlay.update_bar, fraction) then return false end
    end
    return true
end

-- Only these literal read queries are used. NVForever gates script.call behind
-- game.write even for queries; the default manifest does NOT grant that capability.
local READ_QUERIES = {GetActorValueModifier=true, GetEquippedObject=true,
    GetPlayerCurrentAmmo=true, GetPlayerCurrentAmmoRounds=true, GetWeaponHealthPerc=true,
    GetWeaponAmmo=true, GetWeaponRegenRate=true, GetName=true, GetWeaponIsAutomatic=true}
local function query(name, subject, args)
    if not EXTENDED or not READ_QUERIES[name] then return nil end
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

local function optional_text(key, x, y, value, align)
    return text(key, x, y, value, align)
end

local function compass()
    local data = settings.compass and T.compass(T.heading(hud_overlay.world_to_screen)) or nil
    if not optional_text("heading", 0.5, settings.compass_y, data and data.label, "center") then return false end
    for i=1,5 do
        local tick = data and data.ticks[i]
        local x = tick and 0.5+(tick.x-0.5)*settings.scale or 0.5
        local y = tick and settings.compass_y+(tick.y-0.045)*settings.scale or settings.compass_y
        if not optional_text("tick"..i,x,y,tick and tick.label,"center") then return false end
    end
    return true
end

local function ammo()
    local data = EXTENDED and settings.weapon and T.weapon(query, inventory.count) or {}
    local x,y,k = 1-settings.margin,settings.right_y,settings.scale
    if not (optional_text("ammo", x,y,data.ammo,"right")
        and optional_text("ammo_name",x,y+0.04*k,data.name,"right")
        and optional_text("mode",x,y+0.08*k,data.mode,"right")
        and optional_text("cnd",x,y+0.12*k,data.cnd,"right")) then return false end
    if settings.condition_bar and data.cnd_fraction ~= nil then
        return bar("cndbar",y+0.17*k,data.cnd_fraction,1,AMBER,true)
    end
    return clear_group("cndbar")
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
    local ok = true
    if settings.vitals then
        local hp, hp_ref, hp_kind = pool("Health",16)
        local ap, ap_ref, ap_kind = pool("ActionPoints",12)
        if hp == nil or ap == nil then fail("actor data unavailable"); return end
        local x,y,k = settings.margin,settings.left_y,settings.scale
        ok = text("hp_label",x,y,string.format("HP %.0f (%s %.0f)",hp,hp_kind,hp_ref),"left")
            and bar("hp",y+0.07*k,hp,hp_ref,RED,false)
            and text("ap_label",x,y+0.10*k,string.format("AP %.0f (%s %.0f)",ap,ap_kind,ap_ref),"left")
            and bar("ap",y+0.17*k,ap,ap_ref,AMBER,false)
    else
        ok = clear_group("hp") and clear_group("ap")
    end
    if not (ok and compass() and ammo()) then fail("overlay command rejected"); return end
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
    log.info("Unfiltered Immersive HUD 0.4.0: diagnostic; extended=" .. tostring(EXTENDED))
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
