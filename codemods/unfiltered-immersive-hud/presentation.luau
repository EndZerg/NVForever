-- SPDX-License-Identifier: GPL-3.0-or-later
-- Stable API 0.2 configuration and presentation math.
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
        compass=bool("show_compass", true), weapon=bool("show_weapon", true),
        condition_bar=bool("condition_bar", true), animate=bool("animate_bars", true),
        tilt_digits=bool("tilt_digits", true),
        scale=num("scale", 1, 0.75, 1.25), opacity=num("opacity", 1, 0.2, 1),
        margin=num("side_margin", 0.035, 0.02, 0.14),
        left_y=num("left_y", 0.63, 0.48, 0.68),
        right_y=num("right_y", 0.65, 0.48, 0.68),
        compass_y=num("compass_y", 0.045, 0.02, 0.16),
        tilt=num("tilt", 1, 0, 1.5), response=num("response", 0.35, 0.1, 1),
    }
end
function P.approach(previous, target, settings)
    target = math.max(0, math.min(1, target))
    if not settings.animate or not finite(previous) or math.abs(target-previous) < 0.001 then
        return target
    end
    return previous + (target-previous)*settings.response
end
function P.strip(settings, i, n, y, right)
    local width = 0.23*settings.scale
    local x = right and (1-settings.margin-width) or settings.margin
    local rise = 0.036*settings.scale*settings.tilt
    local t = i/(n-1)
    return x+width*i/n, y-rise*(right and (1-t) or t), width/n, 0.014*settings.scale
end
function P.tint(c, opacity)
    return {r=c.r,g=c.g,b=c.b,a=(c.a or 1)*opacity}
end
