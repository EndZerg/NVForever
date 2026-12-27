dofile("digits.luau")
local D=UF_DIGITS
local s={scale=1,tilt=1,tilt_digits=true}
local function icons(parts)
    local out={}; for _,p in ipairs(parts) do if p.digit then out[#out+1]=p end end; return out
end
local l=icons(D.layout("hp_label","HP 185 (base 200)",0.035,0.63,"left",s))
assert(#l==6 and l[1].asset=="assets/digits/l1.png" and l[6].digit=="0")
for i=2,#l do assert(l[i].x>l[i-1].x and l[i].y<l[i-1].y) end
local r=icons(D.layout("ammo","MAG 4294967295 | RES 4294967295 (calc)",0.965,0.65,"right",s))
assert(#r==20 and r[20].asset=="assets/digits/r5.png")
for i=2,#r do assert(r[i].x>r[i-1].x and r[i].y>r[i-1].y) end
assert(r[20].x+r[20].w<=0.965)
assert(#D.layout("heading",nil,0.5,0.02,"center",s)==0)
assert(D.layout("hp_label","HP 123456789012345678",0.1,0.5,"left",s)[1].text=="VALUE TOO WIDE")
assert(#icons(D.layout("ammo_name","AMMO 10mm Round",0.9,0.5,"right",s))==2)
for _,scale in ipairs({0.75,1,1.25}) do for _,tilt in ipairs({0.01,1,1.5}) do
    local cfg={scale=scale,tilt=tilt,tilt_digits=true}
    for _,p in ipairs(D.layout("heading","359 NW",0.5,0.02,"center",cfg)) do assert(p.x>=0 and p.y>=0 and p.y+p.h<=1) end
end end
assert(D.active(s) and not D.active({tilt_digits=true,tilt=0}) and not D.active({tilt_digits=false,tilt=1}))
local worst=3*D.SLICES+5*3; for _,v in pairs(D.CAPS) do worst=worst+v end
assert(worst==126)
local live={}; local puts=0; local reject=false
local function put(k,p) if reject then return false end; live[k]=p; puts=puts+1; return true end
local function remove(k) if reject and live[k] then return false end; live[k]=nil; return true end
assert(D.render("hp_label","HP 185 (base 200)",0.03,0.6,"left",s,put,remove))
assert(D.render("hp_label","HP 1",0.03,0.6,"left",s,put,remove))
assert(live["hp_label:2"].digit=="1" and live["hp_label:3"]==nil)
reject=true; assert(not D.render("hp_label",nil,0.03,0.6,"left",s,put,remove)); reject=false
assert(D.render("hp_label",nil,0.03,0.6,"left",s,put,remove) and next(live)==nil)
print("PASS: rotated asset selection, mirrored layout, all uint32 ammo digits, overflow, config, cleanup and 126-handle bound")
