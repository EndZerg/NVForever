-- Pure Lua host mock. The absence of icon, bar and projection APIs guards the flat layout.
local values = {Health=185, ActionPoints=70}
local bases = {Health=200, ActionPoints=80}
local permanent = {Health=225, ActionPoints=90}
local opts = {tilt_digits=true, tilt=1, show_compass=true, condition_bar=true}
local live, subscriptions = {}, {}
local next_id, draws, updates, calls = 0, 0, 0, 0
local dead, reject_update, reject_release = false, false, false
local deny_permanent, condition, weapon_skill = false, 85, "Guns"

config = {
    get_float=function(key) return opts[key] end,
    get_bool=function(key) return opts[key] end,
}
actors = {
    get_av=function(id,av) assert(id==0x14); return values[av] end,
    get_base_av=function(id,av) assert(id==0x14); return bases[av] end,
    is_dead=function(id) assert(id==0x14); return dead end,
}
events = {subscribe=function(kind) subscriptions[kind]=true end}
log = {info=function() end, warn=function() end}
hud_overlay = {
    draw_text=function(spec)
        next_id=next_id+1
        live[next_id]=spec
        draws=draws+1
        return next_id
    end,
    update_text=function(id,spec)
        assert(live[id])
        if reject_update then return false end
        live[id]=spec
        updates=updates+1
        return true
    end,
}
mod_scope = {
    release_handle=function(id)
        if reject_release then return nil, {code="failed"} end
        if not live[id] then return nil, {code="not-found"} end
        live[id]=nil
        return true
    end,
}
script = {call=function(name, subject, args)
    assert(subject==0x14)
    calls=calls+1
    if name=="GetPermanentActorValue" then
        if deny_permanent then error("denied") end
        return permanent[args[1]]
    elseif name=="GetWeaponHealthPerc" then
        return condition
    elseif name=="IsWeaponSkillType" then
        return args[1]==weapon_skill and 1 or 0
    end
    error("Unexpected command: " .. name)
end}

local function tick()
    for _=1,4 do on_event("tick", {}) end
end
local function rows(hp, ap, cnd, y, font)
    local expected = {[hp or ""] = true, [ap or ""] = true, [cnd or ""] = true}
    local count=0
    for _,spec in pairs(live) do
        assert(expected[spec.text], spec.text)
        assert(spec.y==(y or 0.805) and spec.font_size==(font or 18))
        assert(spec.align=="left" and spec.shadow)
        if spec.text==hp then
            assert(spec.x<0.1)
        elseif spec.text==ap then
            assert(spec.x>0.82)
        else
            assert(spec.x>0.70 and spec.x<0.82)
        end
        expected[spec.text]=nil
        count=count+1
    end
    assert(count==(hp and 1 or 0)+(ap and 1 or 0)+(cnd and 1 or 0), count)
end

dofile("telemetry.luau")
dofile("presentation.luau")
dofile("main.luau")
on_init()
assert(subscriptions.tick and subscriptions["game-loaded"] and subscriptions["new-game"])
rows("HP 185/200 BASE", "AP 70/80 BASE")
tick()
assert(calls==0 and draws==2 and updates==0)
values.Health=150
tick()
rows("HP 150/200 BASE", "AP 70/80 BASE")
assert(updates==1)
bases.Health=nil
tick()
rows("HP 150", "AP 70/80 BASE")
values.Health=nil
tick()
rows(nil, "AP 70/80 BASE")
dead=true
tick()
rows()
dead=false
values.Health=185
bases.Health=200
on_event("new-game", {})
rows("HP 185/200 BASE", "AP 70/80 BASE")
on_shutdown()
tick()
rows()

UF_EXTENDED=true
dofile("main.luau")
on_init()
rows("HP 185/225 PERM", "AP 70/90 PERM", "CND 85%")
condition=100
weapon_skill=nil
tick()
rows("HP 185/225 PERM", "AP 70/90 PERM")
weapon_skill="MeleeWeapons"
tick()
rows("HP 185/225 PERM", "AP 70/90 PERM", "CND 100%")
deny_permanent=true
opts.show_vitals=false
opts.panel_y=0.76
opts.scale=1.25
opts.opacity=0.5
on_config_changed("show_vitals")
tick()
rows(nil, nil, "CND 100%", 0.76, 22.5)
for _,spec in pairs(live) do assert(spec.color.a==0.5) end
opts.show_vitals=true
opts.panel_y=nil
opts.scale=nil
on_config_changed("show_vitals")
tick()
rows("HP 185/200 BASE", "AP 70/80 BASE", "CND 100%")

reject_update=true
reject_release=true
values.Health=99
tick()
local prior_draws=draws
tick()
assert(draws==prior_draws)
reject_update=false
reject_release=false
tick()
rows("HP 99/200 BASE", "AP 70/80 BASE", "CND 100%")
on_event("game-loaded", {})
rows("HP 99/200 BASE", "AP 70/80 BASE", "CND 100%")
opts.enabled=false
on_config_changed("enabled")
tick()
rows()
on_shutdown()
rows()
print("PASS: text-only shared baseline, read-only and Extended readings, legacy settings, live configuration, and handle recovery")
