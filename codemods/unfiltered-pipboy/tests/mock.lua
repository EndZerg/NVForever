dofile("model.luau")
dofile("metadata.luau")
local M=UF_PIP
assert(M.route("MAP","Local")=="Data")
local p,t=M.route("RADIO"); assert(p=="Data" and t==4)
p,t=M.route("DATA","Reputation"); assert(p=="Stats" and t==4)
local rows=M.normalize({{item=1,count=2,name="Beta",kind="WEAP",weight=2,value=10},{item=1,count=1,name="Alpha",kind="WEAP",weight=0,value=20},{item=2,count=1,name="Aid",kind="ALCH",subtype="Medicine"},{item=3,count=0},{item=4,count=1,name="Unknown"}})
assert(#rows==4 and rows[1].id~=rows[2].id and M.metric(rows[2],"value_weight")==nil)
local v,page,pages,n=M.view(rows,"Weapons","","value",true,1,1); assert(v[1].name=="Alpha" and pages==2 and n==2)
v=M.view(rows,"All","","value_weight",true,1,40); assert(v[1].name=="Beta")
v=M.view(rows,"Aid","aid","name",false,1,40); assert(#v==1 and v[1].category=="Medicine")
v=M.view(rows,"All","%","name",false,1,40); assert(#v==0)
assert(M.number(nil)=="--" and M.number(0)=="0" and M.number(10)=="10")
local raw={}; for i=1,300 do raw[i]={item=i,count=1} end
v,page,pages,n=M.view(M.normalize(raw),"All","","name",false,99,40); assert(#v==20 and page==8 and pages==8 and n==300)
local live,opens,destroys,enabled,fail=nil,0,0,false,false
ui_menus={create_panel=function(spec) assert(not live and spec.modal and spec.grid_columns==3); opens=opens+1; live={}; return opens end,
upsert_widget=function(_,w) assert(live and (not w.items or #w.items<=128)); if fail then return false end; live[w.widget_id]=w; return true end,
destroy_panel=function() assert(live); live=nil; destroys=destroys+1; return true end}
actors={get_av=function(_,k) if k=="Health" then return 75 elseif k=="ActionPoints" then return 20 end end,get_base_av=function() return 100 end}
inventory={items=function() return raw end}
config={get_bool=function() return enabled end}; events={subscribe=function() end}; events_v03=events; log={warn=function() end}
dofile("main.luau"); on_init(); assert(opens==0)
enabled=true; on_config_changed("open_preview"); on_event("tick"); assert(live and #live.tabs.labels==5 and #live.items.items==40)
local function event(id,kind,text,int,key) on_event_v03({kind="ui-menu",panel_key=key or "uf_pip_preview",widget_id=id,event_kind=kind,text_value=text,int_value=int}) end
event("next","clicked"); assert(live.paging.text:find("2/8"))
event("search","text-submitted","00000001"); assert(#live.items.items==1)
event("items","list-selected",live.items.items[1].id); assert(live.item_detail.text:find("Form 00000001"))
event("categories","list-selected","Weapons"); assert(#live.items.items==0)
event("close","clicked",nil,nil,"foreign"); assert(live)
event("close","clicked"); assert(not live); on_event("tick"); assert(not live)
on_config_changed("open_preview"); on_event("tick"); assert(live)
fail=true; event("direction","clicked"); assert(not live); fail=false
on_config_changed("open_preview"); on_event("tick"); assert(live)
on_event("game-loaded"); assert(not live); on_shutdown(); assert(opens==destroys)
print("PASS: model routes, sorting, unknowns, pagination, read-only panel, events, failures, cleanup")
-- Metadata-enabled panel integration, using the same read-only interface.
raw={{item=1,count=2},{item=2,count=1}}
mod_interop={call_mod=function(_,_,q) assert(q=="1,2"); return "v1\n1\tWEAP\t20\t2.5\t506973746f6c\n2\tAMMO\t0\t0\t526f756e64" end}
dofile("main.luau"); on_init(); assert(live and live.items.items[1].label=="Pistol")
event("sort","clicked"); event("sort","clicked"); assert(live.sort.label=="Sort: value" and live.items.items[1].label=="Round")
event("direction","clicked"); assert(live.items.items[1].label=="Pistol")
event("totals","clicked"); assert(live.items.items[1].sublabel:find("WGT 5 | VAL 40",1,true))
event("categories","list-selected","Weapons"); assert(#live.items.items==1)
event("search","text-submitted","00000001"); assert(#live.items.items==1)
on_shutdown(); assert(not live)
print("PASS metadata-enabled panel sorting, stack totals, categories and form-ID search")
