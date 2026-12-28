-- SPDX-License-Identifier: GPL-3.0-or-later
-- Pure read-only presentation model for NVForever 0.10.2.
UF_PIP = {}
local M=UF_PIP
M.tabs={"STATUS","INVENTORY","DATA","MAP","RADIO"}
M.categories={"All","Weapons","Apparel","Medicine","Chems","Books","Food & water","Ammo","Misc","Quest","Aid","Unknown"}
M.sorts={"name","value","weight","damage","condition","quantity","dps","value_weight"}
local kinds={WEAP="Weapons",ARMO="Apparel",AMMO="Ammo",BOOK="Books",MISC="Misc",ALCH="Aid"}
local function finite(v) return type(v)=="number" and v==v and math.abs(v)<math.huge end
local function validnum(v) return finite(v) and v>=0 and v or nil end
local function str(v) return type(v)=="string" and v or "" end
function M.clean(v,limit)
    local s=str(v):gsub("[%c]"," ")
    if #s<=limit then return s end
    local cut=limit-3
    while cut>0 and s:byte(cut+1)>=128 and s:byte(cut+1)<192 do cut=cut-1 end
    return s:sub(1,cut).."..."
end
function M.route(tab,sub)
    if tab=="STATUS" then return "Stats",({Overview=0,Health=0,Effects=0,SPECIAL=1,Skills=2,Perks=3,Combat=0})[sub] or 0 end
    if tab=="INVENTORY" then return "Items",({Weapons=0,Apparel=1,Aid=2,Misc=3,Ammo=4})[sub] or nil end
    if tab=="DATA" then if sub=="Reputation" or sub=="Stats" then return "Stats",4 end; return "Data",sub=="Notes" and 3 or 2 end
    if tab=="MAP" then return "Data",sub=="Local" and 0 or 1 end
    if tab=="RADIO" then return "Data",4 end
end
function M.normalize(raw)
    local out={}
    if type(raw)~="table" then return out end
    for i,r in ipairs(raw) do
        if type(r)=="table" and finite(r.item) and r.item>0 and r.item<=4294967295 and r.item%1==0 and finite(r.count) and r.count>0 and r.count%1==0 then
            local category=kinds[r.kind] or "Unknown"
            if r.quest==true then category="Quest"
            elseif r.kind=="ALCH" and (r.subtype=="Medicine" or r.subtype=="Chems" or r.subtype=="Food & water") then category=r.subtype end
            out[#out+1]={id="row-"..i,item=r.item,name=M.clean(r.name,100),category=category,quantity=r.count,value=validnum(r.value),weight=validnum(r.weight),damage=validnum(r.damage),condition=validnum(r.condition),dps=validnum(r.dps),description=M.clean(r.description,300)}
            local o=out[#out]; if o.name=="" then o.name=string.format("Form %08X",r.item) end
        end
    end
    return out
end
function M.metric(r,k)
    if k=="name" then return string.lower(r.name) end
    if k=="value_weight" then if r.value and r.weight and r.weight>0 then return validnum(r.value/r.weight) end; return nil end
    return r[k]
end
function M.view(rows,category,query,sort,desc,page,size)
    local q=string.lower(str(query)); local found={}
    for _,r in ipairs(rows) do
        if (category=="All" or category==r.category or (category=="Aid" and (r.category=="Medicine" or r.category=="Chems" or r.category=="Food & water"))) and (string.find(string.lower(r.name),q,1,true) or string.find(string.format("%08x",r.item),q,1,true)) then found[#found+1]=r end
    end
    table.sort(found,function(a,b)
        local x,y=M.metric(a,sort),M.metric(b,sort)
        if x==nil or y==nil then if x~=y then return y==nil end
        elseif x~=y then if desc then return x>y else return x<y end end
        local an,bn=string.lower(a.name),string.lower(b.name)
        if an~=bn then return an<bn end
        if a.item~=b.item then return a.item<b.item end
        return a.id<b.id
    end)
    size=math.max(1,math.min(128,math.floor(size or 40))); local pages=math.max(1,math.ceil(#found/size))
    page=math.max(1,math.min(pages,math.floor(page or 1))); local slice={}
    for i=(page-1)*size+1,math.min(page*size,#found) do slice[#slice+1]=found[i] end
    return slice,page,pages,#found
end
function M.number(v) if not finite(v) then return "--" end; return string.format("%.2f",v):gsub("%.?0+$","") end
function M.read(fn,...)
    if type(fn)~="function" then return nil end
    local ok,v=pcall(fn,...); if ok then return v end
end
