-- Pure Lua logic test. Does not verify NVForever/Luau host compatibility.
local values, bases = { Health = 185, ActionPoints = 70 }, { Health = 200, ActionPoints = 80 }
local live, next_id, draws, updates, calls = {}, 0, 0, 0, 0
local reject_update, reject_release, dead, deny_mod = false, false, false, false
local ammo_form, rounds, carried, condition = {form = 42}, 12, 20, 85
local subscriptions = {}
local opts = {animate_bars=false, condition_bar=false, tilt_digits=false}
config = {get_float=function(k) return opts[k] end, get_bool=function(k) return opts[k] end}
local yaw, pitch, projection_missing, singular = 0, 0, false, false
local weapon, declared_ammo, regen, automatic = {form=99}, {form=42}, 0, 1
local function project(p)
    if projection_missing then return nil end
    if singular and p.z == 4096 then return nil end
    local h, v = math.rad(yaw), math.rad(pitch)
    return {depth=(p.x-15000)*math.sin(h)*math.cos(v)+(p.y+500)*math.cos(h)*math.cos(v)+(p.z-300)*math.sin(v), on_screen=false}
end
local function draw(spec)
    local allocated=0; for _ in pairs(live) do allocated=allocated+1 end
    assert(allocated<128, "transient handle limit")
    next_id = next_id + 1; draws = draws + 1; live[next_id] = spec
    return next_id
end
local function update(id, spec)
    assert(live[id])
    if reject_update then return false end
    live[id] = spec; updates = updates + 1; return true
end
actors = {
    get_av = function(id, av) assert(id == 0x14); return values[av] end,
    get_base_av = function(id, av) assert(id == 0x14); return bases[av] end,
    is_dead = function(id) assert(id == 0x14); return dead end,
}
local reject_icon=false
hud_overlay = { draw_icon = function(spec) if reject_icon then return nil end; return draw(spec) end, draw_text = draw, draw_bar = draw, update_text = update, update_bar = update, world_to_screen = project }
mod_scope = { release_handle = function(id)
    if reject_release then return nil, {code = "failed"} end
    if not live[id] then return nil, {code = "not-found"} end
    live[id] = nil; return true
end }
events = { subscribe = function(kind) subscriptions[kind] = true end }
log = { info = function() end, warn = function() end }
inventory = { count = function(id, form) assert(id == 0x14 and form == 42); return carried end }
script = { call = function(name, subject, args)
    calls = calls + 1
    if name == "GetActorValueModifier" then
        assert(subject == 0x14 and args[2] == 3)
        if deny_mod then error("denied") end
        if args[1] == 16 then return 25 end
        assert(args[1] == 12); return 10
    elseif name == "GetPlayerCurrentAmmo" then assert(subject == nil); return ammo_form
    elseif name == "GetPlayerCurrentAmmoRounds" then assert(subject == nil); return rounds
    elseif name == "GetWeaponHealthPerc" then assert(subject == 0x14); return condition
    elseif name == "GetEquippedObject" then assert(subject == 0x14 and args[1] == 5); return weapon
    elseif name == "GetWeaponAmmo" then assert(args[1].form == 99); return declared_ammo
    elseif name == "GetWeaponRegenRate" then assert(args[1].form == 99); return regen
    elseif name == "GetName" then assert(args[1].form == 42); return "10mm Round"
    elseif name == "GetWeaponIsAutomatic" then assert(args[1].form == 99); return automatic end
    error("Unexpected command: " .. name)
end }
local function count()
    local n = 0; for _ in pairs(live) do n = n + 1 end; return n
end
local function tick() for _ = 1, 4 do on_event("tick", {}) end end
local function find_text(part)
    for _, spec in pairs(live) do
        if spec.text and string.find(spec.text, part, 1, true) then return true end
    end
    return false
end
local function check_bar(red, fraction)
    local rows, total = {}, 0
    for _, spec in pairs(live) do
        if spec.value ~= nil and ((spec.fill.r < 1) == red) then
            assert(spec.value >= 0 and spec.value <= 1)
            rows[#rows + 1] = spec; total = total + spec.value
        end
    end
    table.sort(rows, function(a,b) return a.x < b.x end)
    assert(#rows == 24 and math.abs(total / 24 - fraction) < 1e-8)
    for i = 2, #rows do
        assert(rows[i].y < rows[i-1].y)
        assert(math.abs(rows[i].x - rows[i-1].x - rows[i-1].w) < 1e-8)
    end
end
dofile("telemetry.luau")
dofile("presentation.luau")
dofile("digits.luau")
for _,h in ipairs({0,45,90,135,180,225,270,315,359}) do
    yaw=h; pitch=37
    local got=UF_TELEMETRY.heading(project)
    assert(math.abs((got-h+180)%360-180) < 1e-8)
end
singular=true; yaw=270; assert(math.abs(UF_TELEMETRY.heading(project)-270)<1e-8); singular=false
pitch=90; assert(UF_TELEMETRY.heading(project)==nil); pitch=0; yaw=0
assert(UF_TELEMETRY.compass(359.9).label=="000 N")
UF_EXTENDED = nil; dofile("main.luau"); on_init()
assert(subscriptions.tick and subscriptions["game-loaded"] and subscriptions["new-game"])
assert(count() == 56 and draws == 56 and calls == 0)
assert(find_text("HP 185 (base 200)") and find_text("AP 70 (base 80)"))
check_bar(true, 185/200); check_bar(false, 70/80)
tick(); assert(updates == 0 and calls == 0)
yaw=91; tick(); assert(find_text("091 E"))
projection_missing=true; tick(); assert(count()==50 and not find_text("091 E"))
projection_missing=false; tick(); assert(count()==56)
values.Health = 100; tick(); check_bar(true, 0.5); assert(find_text("HP 100"))
values.ActionPoints = -10; tick(); check_bar(false, 0)
values.ActionPoints = 100; tick(); check_bar(false, 1)
reject_update = true; reject_release = true; values.Health = 101; tick()
local saved_draws = draws; tick(); assert(draws == saved_draws and count() == 56)
reject_update = false; reject_release = false; tick(); assert(count() == 56)
bases.Health = 0; tick(); assert(count() == 0)
bases.Health = 200; tick(); assert(count() == 56)
dead = true; tick(); assert(count() == 0); dead = false; tick(); assert(count() == 56)
on_event("game-loaded", {}); assert(count() == 56)
on_shutdown(); tick(); assert(count() == 0 and calls == 0)
values.Health = 185; values.ActionPoints = 70
UF_EXTENDED = true; dofile("main.luau"); on_init()
assert(count()==60 and find_text("HP 185 (calc 225)") and find_text("AP 70 (calc 90)"))
check_bar(true, 185/225); check_bar(false, 70/90)
assert(find_text("MAG 12 | RES 8 (calc)") and find_text("CND 85%"))
assert(find_text("AMMO 10mm Round") and find_text("AUTO FLAG"))
regen=2; rounds=12; carried=4; tick(); assert(find_text("MAG 12 | RES 4 (calc)"))
regen=0; tick(); assert(find_text("MAG 4 | RES 0 (calc)"))
declared_ammo={form=100}; tick(); assert(find_text("MAG 12 | INV? 4") and find_text("AMMO? 10mm Round"))
automatic=0; tick(); assert(find_text("NONAUTO FLAG"))
condition=200; tick(); assert(not find_text("CND") and count()==59)
condition=50; tick(); assert(find_text("CND 50%") and count()==60)
ammo_form=nil; tick(); assert(count()==57 and not find_text("MAG") and find_text("CND 50%"))
weapon=nil; tick(); assert(count()==56 and not find_text("CND"))
weapon={form=99}; ammo_form={form=42}; rounds=-1; tick(); assert(count()==59 and not find_text("MAG"))
rounds=5; deny_mod=true; tick(); assert(count()==60 and find_text("HP 185 (base 200)"))
on_event("new-game", {}); assert(count()==60)
on_shutdown(); tick(); assert(count()==0)
print("PASS: default/extended, compass projection/cardinals/wrap/pitch/fallback, ammo direct/list/regen/empty, flags, CND, pool, dirty updates, failure cleanup, reload and shutdown")

-- New presentation tests; existing regression runs with animation/CND bar off.
local P = UF_PRESENTATION
local cfg = P.settings({get_float=function(k) return ({scale=99,opacity=0/0,tilt=-4})[k] end})
assert(cfg.scale==1.25 and cfg.opacity==1 and cfg.tilt==0)
assert(P.approach(1,0,cfg)==0.65 and P.approach(nil,0.2,cfg)==0.2)
opts = {tilt_digits=false, animate_bars=true, condition_bar=true, response=0.5, opacity=0.6, scale=1.2}
values.Health=200; values.ActionPoints=80; deny_mod=true; condition=80
UF_EXTENDED=true; dofile("main.luau"); on_init()
assert(count()==84)
values.Health=0; tick(); check_bar(true,0.5); assert(find_text("HP 0"))
tick(); check_bar(true,0.25)
for i=1,20 do tick() end; check_bar(true,0)
local right={}
for _,spec in pairs(live) do
    if spec.value~=nil then
        assert(math.abs(spec.fill.a-0.6)<1e-8)
        if spec.x>0.5 then right[#right+1]=spec end
    end
end
assert(#right==24); table.sort(right,function(a,b) return a.x<b.x end)
assert(right[1].y<right[24].y)
opts.show_compass=false; opts.show_vitals=false; opts.tilt=0; on_config_changed("tilt"); tick()
assert(count()==28 and not find_text("HP "))
for _,spec in pairs(live) do if spec.value~=nil then assert(math.abs(spec.y-(0.65+0.17*1.2))<1e-8) end end
opts.enabled=false; on_config_changed("enabled"); tick(); assert(count()==0)
opts.enabled=true; on_config_changed("enabled"); tick(); assert(count()==28)
opts.show_weapon=false; on_config_changed("show_weapon"); tick(); assert(count()==0)
on_shutdown(); assert(count()==0)
print("PASS: configuration bounds, animation, mirrored CND, opacity, scale, live configuration, component toggles")

-- Integration smoke with mock host: no ASCII digits in any native text.
local function assert_rotated()
    local icons=0
    for _,spec in pairs(live) do
        if spec.text then assert(not spec.text:find("[0-9]")) end
        if spec.asset then
            assert(spec.asset:match("^assets/digits/[lr][0-9]%.png$"))
            assert(spec.w>0 and spec.h>0 and spec.x>=0 and spec.y>=0)
            icons=icons+1
        end
    end
    assert(icons>0 and count()<=126)
end
opts={tilt_digits=true,animate_bars=false,condition_bar=true}
values.Health=185; values.ActionPoints=70; bases.Health=200; bases.ActionPoints=80
rounds=12; carried=20; condition=85; yaw=91; deny_mod=false
UF_EXTENDED=true; dofile("main.luau"); on_init()
assert_rotated()
local n=draws; tick(); assert(draws==n)
values.Health=9; rounds=1; yaw=359; tick(); assert_rotated()
rounds=4294967295; carried=4294967295; regen=2; tick(); assert_rotated()
reject_icon=true; values.Health=55; tick(); assert(count()==0)
reject_icon=false; tick(); assert_rotated()
opts.tilt=0; on_config_changed("tilt"); tick(); assert(find_text("HP 55"))
opts.tilt=1; on_config_changed("tilt"); tick(); assert_rotated()
opts.enabled=false; on_config_changed("enabled"); tick(); assert(count()==0)
opts.enabled=true; on_config_changed("enabled"); tick(); assert_rotated()
on_shutdown(); assert(count()==0)
print("PASS: integrated mock tilted HUD, icon failure, maximum ammo, config transitions and shutdown")

-- Default-on tilted mode needs no script.call and animates the 12-strip bars.
opts={response=0.5}; UF_EXTENDED=nil; values.Health=200; values.ActionPoints=80
local prior_calls=calls; dofile("main.luau"); on_init(); assert_rotated()
local function tilted_health()
    local n,total=0,0
    for _,spec in pairs(live) do
        if spec.value~=nil and spec.fill.r<1 then n=n+1; total=total+spec.value end
    end
    assert(n==12); return total/n
end
assert(tilted_health()==1 and calls==prior_calls)
values.Health=0; tick(); assert(tilted_health()==0.5); assert_rotated()
local before=draws; reject_release=true; values.Health=42; tick(); tick(); assert(draws==before)
reject_release=false; tick(); assert_rotated(); assert(calls==prior_calls)
on_shutdown(); assert(count()==0)
print("PASS: default-on tilted animation, read-only path, transient allocation and failed-release retry")
