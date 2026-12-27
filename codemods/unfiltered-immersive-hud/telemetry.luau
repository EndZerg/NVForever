-- SPDX-License-Identifier: GPL-3.0-or-later
-- Stable NVForever v0.10.2. Pure telemetry logic, no game writes.
UF_TELEMETRY = {}
local T = UF_TELEMETRY
local atan2 = math.atan2 or math.atan
local function finite(n)
    return type(n) == "number" and n == n and math.abs(n) < math.huge
end
local function integer(n)
    return finite(n) and n >= 0 and n % 1 == 0 and n <= 4294967295
end
local function form_id(v)
    return type(v) == "table" and integer(v.form) and v.form > 0 and v.form or nil
end

-- The tagged engine returns signed camera-forward depth even off screen.
-- Depth(P+d)-Depth(P-d) = 2*d dot camera_forward. Game +Y is north, +X east.
function T.heading(project)
    local function depth(x, y, z)
        local ok, p = pcall(project, {x=x, y=y, z=z})
        if ok and type(p) == "table" and finite(p.depth) then return p.depth end
        return nil
    end
    local function sample(x, y, z)
        local d = 8192
        local xp, xm = depth(x+d,y,z), depth(x-d,y,z)
        local yp, ym = depth(x,y+d,z), depth(x,y-d,z)
        if not (xp and xm and yp and ym) then return nil end
        local east, north = (xp-xm)/(2*d), (yp-ym)/(2*d)
        local len = math.sqrt(east*east+north*north)
        if not finite(len) or len < 0.02 or len > 1.02 then return nil end
        return (math.deg(atan2(east,north)) % 360)
    end
    -- If a probe lands on the camera's projection singularity, use another center.
    return sample(1024,2048,4096) or sample(-1536,3072,6144)
end

local cardinals = {[0]="N",[45]="NE",[90]="E",[135]="SE",[180]="S",[225]="SW",[270]="W",[315]="NW"}
function T.compass(heading)
    if not finite(heading) then return nil end
    local h = math.floor(heading+0.5) % 360
    local nearest = math.floor((h+15)/30)*30
    local ticks = {}
    for i=-2,2 do
        local bearing, delta = (nearest+i*30)%360, nearest+i*30-h
        ticks[#ticks+1] = {x=0.5+delta*0.0032, y=0.095+0.020*(delta/75)^2,
            label=cardinals[bearing] or tostring(bearing)}
    end
    return {label=string.format("%03d %s", h, cardinals[(math.floor((h+22.5)/45)*45)%360]), ticks=ticks}
end

-- The script-facing ammo selector may be a first-carried fallback, not the live
-- Combat selection. Only a direct WEAP ammo form matching the query supports
-- the normal/recharging reserve formula. Even then label CALC until runtime parity.
function T.weapon(query, count)
    local weapon = query("GetEquippedObject", 0x14, {5})
    local wid = form_id(weapon)
    if not wid then return {} end
    local result = {}
    local cnd = query("GetWeaponHealthPerc", 0x14, {})
    if finite(cnd) and cnd >= 0 and cnd <= 100 then
        result.cnd = string.format("CND %.0f%%",cnd)
        result.cnd_fraction = cnd/100
    end
    local ammo = query("GetPlayerCurrentAmmo", nil, {})
    local aid = form_id(ammo)
    if not aid then return result end
    local rounds = query("GetPlayerCurrentAmmoRounds", nil, {})
    local total = count(0x14, aid)
    local declared = form_id(query("GetWeaponAmmo", nil, {weapon}))
    local regen = query("GetWeaponRegenRate", nil, {weapon})
    local direct = declared == aid
    if integer(rounds) and integer(total) then
        if direct and finite(regen) and regen >= 0 then
            local mag = regen > 0 and rounds or math.min(rounds,total)
            local reserve = regen > 0 and total or math.max(0,total-rounds)
            result.ammo = string.format("MAG %.0f | RES %.0f (calc)", mag, reserve)
        else
            result.ammo = string.format("MAG %.0f | INV? %.0f",rounds,total)
        end
    end
    local name = query("GetName", nil, {ammo})
    -- Do not truncate arbitrary UTF-8 by bytes; omit excessively long names.
    if type(name) == "string" and #name > 0 and #name <= 96 and not name:find("[%c]") then
        result.name = (direct and "AMMO " or "AMMO? ") .. name
    end
    local automatic = query("GetWeaponIsAutomatic", nil, {weapon})
    if automatic == 1 then result.mode = "AUTO FLAG" end
    if automatic == 0 then result.mode = "NONAUTO FLAG" end
    return result
end
