-- Pure Lua/Luau logic test, not NVForever host compatibility.
-- Run from package directory: lua tests/mock.lua
local values = { Health = 185, ActionPoints = 70 }
local bases = { Health = 200, ActionPoints = 80 }
local live, next_id, draws, updates = {}, 0, 0, 0
local reject_update = false
local subscriptions = {}
local function draw(spec)
    next_id = next_id + 1
    draws = draws + 1
    live[next_id] = spec
    return next_id
end
local function update(id, spec)
    assert(live[id])
    if reject_update then return false end
    live[id] = spec
    updates = updates + 1
    return true
end
actors = {
    get_av = function(id, av) assert(id == 0x14); return values[av] end,
    get_base_av = function(id, av) assert(id == 0x14); return bases[av] end,
}
hud_overlay = { draw_text = draw, draw_bar = draw, update_text = update, update_bar = update }
mod_scope = { release_handle = function(id) live[id] = nil; return true end }
events = { subscribe = function(kind) subscriptions[kind] = true end }
log = { info = function() end, warn = function() end }
local function count()
    local n = 0
    for _ in pairs(live) do n = n + 1 end
    return n
end
local function tick()
    for _ = 1, 4 do on_event("tick", {}) end
end
local function find_text(part)
    for _, spec in pairs(live) do
        if spec.text and string.find(spec.text, part, 1, true) then return true end
    end
    return false
end
dofile("main.luau")
on_init()
assert(subscriptions.tick and subscriptions["game-loaded"] and subscriptions["new-game"])
assert(count() == 4 and draws == 4)
assert(find_text("HP  185 (base 200)") and find_text("AP  70 (base 80)"))
tick()
assert(updates == 0)
values.Health = 100
tick()
assert(count() == 4 and updates == 2 and find_text("HP  100"))
values.ActionPoints = -10
tick()
for _, spec in pairs(live) do
    if spec.value then assert(spec.value >= 0 and spec.value <= 1) end
end
bases.Health = 0
tick()
assert(count() == 0)
bases.Health = 200
tick()
assert(count() == 4)
reject_update = true
values.Health = 101
tick()
assert(count() == 0)
reject_update = false
tick()
assert(count() == 4)
on_event("game-loaded", {})
assert(count() == 4)
on_shutdown()
assert(count() == 0)
tick()
assert(count() == 0)
print("PASS: mock overlay lifecycle, dirty updates, bounds, invalid data, rejected update, reload and shutdown")
