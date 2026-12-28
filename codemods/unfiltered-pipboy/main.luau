-- SPDX-License-Identifier: GPL-3.0-or-later
-- Standalone diagnostic panel, NOT a wrist display replacement.
local M=assert(UF_PIP)
local B=assert(UF_PIP_META)
local metadata_ready=false
local stack_totals=false
local amber={r=1,g=0.741,b=0.314,a=1}
local panel,retired,pending,blocked=nil,false,false,false
local rows,shown,category,query,page,selected={}, {}, "All","",1,nil
local prefs={}
local function pref() if not prefs[category] then prefs[category]={sort="name",desc=false} end; return prefs[category] end
local function close()
    if not panel then return true end
    local ok,result,err=pcall(ui_menus.destroy_panel,panel)
    if ok and (result or (type(err)=="table" and err.code=="not-found")) then panel=nil; return true end
    blocked=true; return false
end
local function put(w) assert(ui_menus.upsert_widget(panel,w),"widget rejected: "..w.widget_id) end
local function label(id,tab,order,span,text,align)
    put({widget_id=id,kind="label",parent_tab=tab,order=order,grid_span=span,text=text,color=amber,font_size=15,align=align or "left"})
end
local function button(id,tab,order,span,text,enabled)
    put({widget_id=id,kind="button",parent_tab=tab,order=order,grid_span=span,label=text,enabled=enabled~=false,accent=true})
end
local function list(id,tab,order,span,items,sel,height)
    put({widget_id=id,kind="scroll-list",parent_tab=tab,order=order,grid_span=span,items=items,selected_id=sel,max_height_px=height})
end
local function av(name,base) return M.number(M.read(base and actors.get_base_av or actors.get_av,20,name)) end
local function status()
    label("vitals",0,10,1,"VITALS\nHP "..av("Health").." / base "..av("Health",true).."\nAP "..av("ActionPoints").." / base "..av("ActionPoints",true).."\nRAD --\nLimb conditions: unavailable\nActive effects: native STATUS")
    label("silhouette",0,11,1,"CHARACTER\n  O  \n /|\\ \n  |  \n / \\ \nStatic schematic", "center")
    local s="S.P.E.C.I.A.L."
    for _,k in ipairs({"Strength","Perception","Endurance","Charisma","Intelligence","Agility","Luck"}) do s=s.."\n"..k.." "..av(k) end
    label("special",0,12,1,s)
    label("status_more",0,20,3,"Overview | SPECIAL | Combat | Health | Effects | Perks | Skills\nUse native STATS for detailed stats, healing and actions. No inferred limb data.")
end
local function inventory_snapshot()
    local source=M.read(inventory.items,20)
    local enriched; enriched,metadata_ready=B.enrich(source,mod_interop and mod_interop.call_mod)
    rows=M.normalize(enriched); selected=nil
end
local function inventory_view()
    local p=pref(); local pages,total
    if not metadata_ready and p.sort~="name" and p.sort~="quantity" then p.sort="name" end
    shown,page,pages,total=M.view(rows,category,query,p.sort,p.desc,page,40)
    local cats={}; for i,k in ipairs(M.categories) do cats[i]={id=k:gsub("[^%w]","_"),label=k} end
    list("categories",1,20,1,cats,category:gsub("[^%w]","_"),280)
    local items,detail={},nil
    for i,r in ipairs(shown) do
        items[i]={id=r.id,label=r.name,sublabel="DMG -- | WGT "..M.number(r.weight and r.weight*(stack_totals and r.quantity or 1)).." | VAL "..M.number(r.value and r.value*(stack_totals and r.quantity or 1)),badge="x"..r.quantity}
        if r.id==selected then detail=r end
    end
    if not detail then selected=nil end
    list("items",1,21,1,items,selected,280)
    label("item_detail",1,22,1,detail and (detail.name.."\nQuantity "..detail.quantity.."\nUnit value "..M.number(detail.value).." | Unit weight "..M.number(detail.weight).."\nValue/weight "..M.number(M.metric(detail,"value_weight")).."\nCND --\nRead-only aggregate stack") or "ITEM DETAILS\nSelect an item.\nNo equipment actions.")
    label("paging",1,30,1,string.format("%d items | page %d/%d",total,page,pages))
    button("prev",1,31,1,"Previous",page>1); button("next",1,32,1,"Next",page<pages)
    button("sort",1,40,1,"Sort: "..p.sort); button("direction",1,41,1,p.desc and "Descending" or "Ascending")
    button("totals",1,42,1,stack_totals and "Display: stack" or "Display: unit")
    label("limits",1,43,3,(metadata_ready and "Base form metadata" or "Metadata unavailable - ID/count only").." | Sort uses unit values. Native inventory for actions.")
end
local function build()
    if panel or retired or blocked then return end
    panel=assert(ui_menus.create_panel({panel_key="uf_pip_preview",title="UNFILTERED PIP-BOY 0.2.0 / READ-ONLY PREVIEW",x=0.08,y=0.08,w=0.84,h=0.84,modal=true,layout="grid",grid_columns=3,bg_color={r=0.025,g=0.021,b=0.014,a=0.98},border_color=amber,accent_color=amber,visible=true}))
    put({widget_id="tabs",kind="tabs",order=0,grid_span=3,labels=M.tabs,active_index=0})
    status(); inventory_snapshot()
    put({widget_id="search",kind="text-input",parent_tab=1,order=10,grid_span=3,label="Search inventory",placeholder="Name or form ID",text=query,max_len=80})
    inventory_view()
    label("data",2,10,3,"QUESTS | NOTES | REPUTATION | STATS\nNative DATA / STATS required. Quest list, objectives and tracking are not available in this preview.")
    label("map",3,10,3,"WORLD MAP | LOCAL MAP\nNative MAP required. No fabricated map, markers or travel actions.")
    label("radio",4,10,3,"RADIO\nNative RADIO required. Station list, playback and volume are not controlled here.")
    button("close",nil,99,3,"CLOSE PREVIEW")
end
local function guard(fn)
    local ok,err=pcall(fn)
    if not ok then log.warn("unfiltered-pipboy: "..tostring(err)); blocked=true; close() end
end
local function enabled() return M.read(config.get_bool,"open_preview")==true end
function on_init()
    events_v03.subscribe("ui-menu"); events.subscribe("tick"); events.subscribe("game-loaded"); events.subscribe("new-game")
    if enabled() then guard(build) end
end
function on_config_changed(key) if key=="open_preview" then pending=true end end
function on_event(kind,_)
    if retired then return end
    if kind=="game-loaded" or kind=="new-game" then close(); return end
    if kind=="tick" and pending then
        pending=false; if close() then blocked=false; if enabled() then guard(build) end end
    end
end
function on_event_v03(ev,data)
    if type(ev)=="string" then if ev~="ui-menu" or type(data)~="table" then return end; ev=data
    elseif type(ev)~="table" or ev.kind~="ui-menu" then return end
    if retired or not panel or ev.panel_key~="uf_pip_preview" then return end
    guard(function()
        local id,k=ev.widget_id,ev.event_kind
        if k=="panel-closed" or (k=="clicked" and id=="close") then close(); return end
        if blocked then return end
        if k=="tab-changed" and id=="tabs" then if ev.int_value==0 then status() elseif ev.int_value==1 then inventory_snapshot(); inventory_view() end; return end
        if id=="categories" and k=="list-selected" then
            for _,c in ipairs(M.categories) do if c:gsub("[^%w]","_")==ev.text_value then category=c; page=1; selected=nil; break end end
        elseif id=="search" and (k=="text-submitted" or k=="text-changed") then query=M.clean(ev.text_value,80); page=1; selected=nil
        elseif id=="items" and k=="list-selected" then selected=ev.text_value
        elseif k=="clicked" and id=="prev" then page=page-1
        elseif k=="clicked" and id=="next" then page=page+1
        elseif k=="clicked" and id=="sort" then local p=pref(); local options=metadata_ready and B.sorts or {"name","quantity"}; local i=1; for j,k in ipairs(options) do if k==p.sort then i=j; break end end; p.sort=options[i%#options+1]; page=1
        elseif k=="clicked" and id=="totals" then stack_totals=not stack_totals
        elseif k=="clicked" and id=="direction" then local p=pref(); p.desc=not p.desc; page=1
        else return end
        inventory_view()
    end)
end
function on_shutdown() retired=true; close() end
