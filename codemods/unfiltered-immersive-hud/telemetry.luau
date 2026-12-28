-- SPDX-License-Identifier: GPL-3.0-or-later
-- Stable NVForever v0.10.2. Pure telemetry logic, no game writes.
UF_TELEMETRY = {}
local T = UF_TELEMETRY
local atan2 = math.atan2 or math.atan
local function finite(n)
    return type(n) == "number" and n == n and math.abs(n) < math.huge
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
