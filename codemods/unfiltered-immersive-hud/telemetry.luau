-- SPDX-License-Identifier: GPL-3.0-or-later
-- Stable NVForever v0.10.2. Pure telemetry logic, no game writes.
UF_TELEMETRY = {}
local T = UF_TELEMETRY
local atan2 = math.atan2 or math.atan
local function finite(n)
    return type(n) == "number" and n == n and math.abs(n) < math.huge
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

-- GetWeaponHealthPerc returns 100 for an empty equipment slot.
-- Require a recognized equipped weapon skill before showing that specific value.
local WEAPON_SKILLS = {"Guns", "EnergyWeapons", "MeleeWeapons", "Unarmed", "Explosives", "BigGuns"}
function T.weapon_condition(query)
    local condition = query("GetWeaponHealthPerc")
    if not finite(condition) or condition < 0 or condition > 100 then return nil end
    if condition < 100 then return condition end
    for _, skill in ipairs(WEAPON_SKILLS) do
        if query("IsWeaponSkillType", {skill}) == 1 then return condition end
    end
    return nil
end
