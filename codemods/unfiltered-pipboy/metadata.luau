-- SPDX-License-Identifier: GPL-3.0-or-later
-- Optional, bounded read-only metadata protocol for NVForever 0.10.2.
UF_PIP_META={}
local B=UF_PIP_META
B.sorts={"name","quantity","value","weight","value_weight"}
local function valid_id(v) return type(v)=="number" and v>0 and v<=4294967295 and v%1==0 end
local function number(s) local n=tonumber(s); if n and n>=0 and n<math.huge then return n end end
local function decode(s)
    if #s>200 or #s%2~=0 or s:find("[^0-9a-f]") then return nil end
    local name=s:gsub("..",function(h) return string.char(tonumber(h,16)) end)
    if utf8 and utf8.len and not utf8.len(name) then return nil end
    return name
end
function B.parse(reply,requested)
    if type(reply)~="string" or #reply>8192 or reply:sub(1,3)~="v1\n" then return nil end
    local out={}
    for line in reply:sub(4):gmatch("[^\n]+") do
        local id,kind,value,weight,name=line:match("^(%d+)\t([A-Z0-9]*)\t([^\t]*)\t([^\t]*)\t([0-9a-f]*)$")
        id=tonumber(id)
        if not valid_id(id) or not requested[id] or out[id] or #kind>4 then return nil end
        local decoded=decode(name); local val,w=number(value),number(weight)
        if decoded==nil or (value~="" and val==nil) or (weight~="" and w==nil) then return nil end
        out[id]={name=decoded,kind=kind,value=val,weight=w}
    end
    for id in pairs(requested) do if not out[id] then return nil end end
    return out
end
function B.enrich(source,call)
    if type(source)~="table" then return {},false end
    local all,ids,seen={}, {}, {}
    for _,r in ipairs(source) do
        if type(r)=="table" and valid_id(r.item) then
            all[#all+1]={item=r.item,count=r.count}
            if not seen[r.item] then seen[r.item]=true; ids[#ids+1]=r.item end
        end
    end
    if type(call)~="function" or #ids>2048 then return all,false end
    local metadata={}
    for i=1,#ids,32 do
        local q,requested={},{}
        for j=i,math.min(i+31,#ids) do q[#q+1]=tostring(ids[j]); requested[ids[j]]=true end
        local ok,reply=pcall(call,"unfiltered-pipboy-metadata","lookup-v1",table.concat(q,","))
        local batch=ok and B.parse(reply,requested) or nil
        if not batch then return all,false end
        for id,m in pairs(batch) do metadata[id]=m end
    end
    for _,r in ipairs(all) do for k,v in pairs(metadata[r.item]) do r[k]=v end end
    return all,true
end
