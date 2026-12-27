-- Pure Lua logic test. Does not verify NVForever/Luau host compatibility.
local values, bases = { Health = 185, ActionPoints = 70 }, { Health = 200, ActionPoints = 80 }
local live, next_id, draws, updates, calls = {}, 0, 0, 0, 0
local reject_update, reject_release, dead, deny_mod = false, false, false, false
local ammo_form, rounds, carried, condition = {form = 42}, 12, 20, 85
local subscriptions = {}
local function draw(spec)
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
hud_overlay = { draw_text = draw, draw_bar = draw, update_text = update, update_bar = update }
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
    elseif name == "GetWeaponHealthPerc" then assert(subject == 0x14); return condition end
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
UF_EXTENDED = nil; dofile("main.luau"); on_init()
assert(subscriptions.tick and subscriptions["game-loaded"] and subscriptions["new-game"])
assert(count() == 50 and draws == 50 and calls == 0)
assert(find_text("HP 185 (base 200)") and find_text("AP 70 (base 80)"))
check_bar(true, 185/200); check_bar(false, 70/80)
tick(); assert(updates == 0 and calls == 0)
values.Health = 100; tick(); check_bar(true, 0.5); assert(find_text("HP 100"))
values.ActionPoints = -10; tick(); check_bar(false, 0)
values.ActionPoints = 100; tick(); check_bar(false, 1)
reject_update = true; reject_release = true; values.Health = 101; tick()
local saved_draws = draws; tick(); assert(draws == saved_draws and count() == 50)
reject_update = false; reject_release = false; tick(); assert(count() == 50)
bases.Health = 0; tick(); assert(count() == 0)
bases.Health = 200; tick(); assert(count() == 50)
dead = true; tick(); assert(count() == 0); dead = false; tick(); assert(count() == 50)
on_event("game-loaded", {}); assert(count() == 50)
on_shutdown(); tick(); assert(count() == 0 and calls == 0)
values.Health = 185; values.ActionPoints = 70
UF_EXTENDED = true; dofile("main.luau"); on_init()
assert(count() == 52 and find_text("HP 185 (calc 225)") and find_text("AP 70 (calc 90)"))
check_bar(true, 185/225); check_bar(false, 70/90)
assert(find_text("MAG 12  |  INV 20") and find_text("CND 85%"))
rounds = 0; carried = 8; tick(); assert(find_text("MAG 0  |  INV 8"))
condition = 200; tick(); assert(not find_text("CND") and count() == 51)
condition = 50; tick(); assert(find_text("CND 50%") and count() == 52)
ammo_form = nil; tick(); assert(count() == 50 and not find_text("MAG"))
ammo_form = {form = 42}; rounds = -1; tick(); assert(count() == 50)
rounds = 5; deny_mod = true; tick(); assert(count() == 52 and find_text("HP 185 (base 200)"))
on_event("new-game", {}); assert(count() == 52)
on_shutdown(); tick(); assert(count() == 0)
print("PASS: default/extended permissions, slopes, bounds, dirty updates, modifiers, ammo, CND, failure cleanup, death, reload and shutdown")
