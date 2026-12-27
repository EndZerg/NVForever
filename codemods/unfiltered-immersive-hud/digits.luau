-- SPDX-License-Identifier: GPL-3.0-or-later
-- NVForever 0.10.2, API 0.2. Pre-rotated PNG digits; no engine patch.
UF_DIGITS = {}
local D = UF_DIGITS
D.SLICES = 12
D.CAPS = {hp_label=15, ap_label=15, ammo=23, ammo_name=12, mode=1, cnd=5, heading=4}
function D.cap(key) return D.CAPS[key] or 3 end
function D.active(s) return s.tilt_digits and s.tilt > 0 end
local function chars(s)
    if utf8 and utf8.len then return utf8.len(s) or #s end
    return #s
end
-- Worst case: 36 bars + 75 explicit slots + five 3-slot compass ticks = 126.
function D.layout(key, value, x, y, align, s)
    if value == nil then return {} end
    local cap = D.cap(key)
    local parts, pos = {}, 1
    while pos <= #value do
        local a,b = value:find("[0-9]+",pos)
        if not a then parts[#parts+1]={text=value:sub(pos)}; break end
        if a>pos then parts[#parts+1]={text=value:sub(pos,a-1)} end
        for i=a,b do parts[#parts+1]={digit=value:sub(i,i)} end
        pos=b+1
    end
    if #parts>cap or chars(value)>40 then parts={{text="VALUE TOO WIDE"}} end
    local side = (align=="right" or (align=="center" and x>0.5)) and "r" or "l"
    -- Estimated normalized advance for native text; native glyph metrics unavailable.
    -- Shrink the row to fit its allotted width. No numerical truncation.
    local k=s.scale
    local units=0
    for _,p in ipairs(parts) do
        p.units=p.digit and 1 or chars(p.text)*0.82
        units=units+p.units
    end
    local limit=align=="center" and (key=="heading" and 0.12 or 0.075) or 0.36
    local step=math.min(0.012*k,limit/math.max(units,1))
    local h=0.024*k*math.min(1,step/(0.012*k))
    local width=units*step
    local left=align=="right" and x-width or (align=="center" and x-width/2 or x)
    local slope=(side=="r" and 1 or -1)*0.036/0.23*s.tilt
    local top=y+math.min((left-x)*slope,(left+width-x)*slope)
    local bottom=y+math.max((left-x)*slope,(left+width-x)*slope)+h
    local shift=math.max(0,-top)-math.max(0,bottom-1)
    local cursor=left
    for _,p in ipairs(parts) do
        p.x,p.y=cursor,y+(cursor-x)*slope+shift
        p.w,p.h=step,h
        p.font=math.max(8,16*k*math.min(1,step/(0.012*k)))
        if p.digit then p.asset="assets/digits/"..side..p.digit..".png" end
        cursor=cursor+p.units*step
    end
    return parts
end
-- Reconcile a fixed-size group. Draw-only icons must be released before
-- replacing them. Unchanged specs keep their owned handles. Errors propagate
-- to main's fail/cleanup path; no upright fallback when tilt is enabled.
function D.render(key, value, x,y,align,s,put,remove)
    local parts=D.layout(key,value,x,y,align,s)
    for i=#parts+1,D.cap(key) do if not remove(key..":"..i) then return false end end
    for i,p in ipairs(parts) do
        if not put(key..":"..i,p) then return false end
    end
    return true
end
