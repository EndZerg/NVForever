-- SPDX-License-Identifier: GPL-3.0-or-later
-- Stable API 0.2 configuration.
UF_PRESENTATION = {}
local P = UF_PRESENTATION
local function finite(n)
    return type(n) == "number" and n == n and math.abs(n) < math.huge
end
local function read(getter, key, fallback)
    local ok, value = pcall(getter, key)
    if ok and value ~= nil then return value end
    return fallback
end
function P.settings(host)
    host = host or {}
    local function num(key, default, lo, hi)
        local v = read(host.get_float, key, default)
        if not finite(v) then return default end
        return math.max(lo, math.min(hi, v))
    end
    local function bool(key, default)
        local v = read(host.get_bool, key, default)
        if type(v) == "boolean" then return v end
        return default
    end
    return {
        enabled=bool("enabled", true), vitals=bool("show_vitals", true),
        weapon=bool("show_weapon", true),
        scale=num("scale", 1, 0.75, 1.25), opacity=num("opacity", 0.95, 0.2, 1),
        margin=num("side_margin", 0.04, 0.02, 0.10),
        y=num("panel_y", 0.805, 0.70, 0.82),
    }
end
