dofile("model.luau"); dofile("metadata.luau")
local B,M=UF_PIP_META,UF_PIP
local raw={{item=1,count=2},{item=2,count=1},{item=1,count=3}}
local calls=0
local function call(target,method,payload)
    calls=calls+1; assert(target=="unfiltered-pipboy-metadata" and method=="lookup-v1" and payload=="1,2")
    return "v1\n1\tWEAP\t20\t2.5\t506973746f6c\n2\tAMMO\t0\t0\t"
end
local out,ok=B.enrich(raw,call); assert(ok and calls==1 and raw[1].name==nil)
local rows=M.normalize(out); assert(rows[1].name=="Pistol" and rows[1].category=="Weapons" and rows[2].value==0 and rows[2].weight==0 and rows[1].id~=rows[3].id)
assert(M.metric(rows[1],"value_weight")==8 and M.metric(rows[2],"value_weight")==nil)
assert(#M.view(rows,"Weapons","00000001","value",true,1,40)==2)
for _,reply in ipairs({"bad","v1\n1\tWEAP\t20\t2\tzz","v1\n3\tWEAP\t20\t2\t","v1\n1\tWEAP\t20\t2\t","v1\n1\tWEAP\t20\t2\t\n1\tWEAP\t20\t2\t"}) do
    local fallback,ready=B.enrich(raw,function() return reply end); assert(not ready and fallback[1].name==nil and #fallback==3)
end
local fallback,ready=B.enrich(raw,function() error("denied") end); assert(not ready and #fallback==3)
local many={}; for i=1,65 do many[i]={item=i,count=1} end
calls=0; out,ok=B.enrich(many,function(_,_,q) calls=calls+1; local lines={"v1"}; local n=0; for id in q:gmatch("%d+") do n=n+1; lines[#lines+1]=id.."\tMISC\t\t\t" end; assert(n<=32); return table.concat(lines,"\n") end); assert(ok and calls==3 and #out==65)
print("PASS metadata protocol, unknowns, batching, duplicates, zero weight, search and fallback")
