-- Pustaka gambar robot kucing. Dipakai lewat alat/gambar.sh. Skrip pemakai memanggil f(tag, ms, o)
-- untuk tiap frame; keterangan `o` ada di atas fungsi selesai().
local s=app.open(app.params.f)
C={["0"]="2b2440",["1"]="a8898c",["2"]="f3e6d0",["3"]="d6bfae",["4"]="4fe3f0",["5"]="1f8fa8",["6"]="fffaf0",["7"]="d2fdff",["8"]="6b6680",["9"]="1b2036",a="f58fa6"}
for k,h in pairs(C) do C[k]=app.pixelColor.rgba(tonumber(h:sub(1,2),16),tonumber(h:sub(3,4),16),tonumber(h:sub(5,6),16),255) end
local L={} for _,l in ipairs(s.layers) do L[l.name]=l end
local dasar={} for _,t in ipairs(s.tags) do if t.name=="sapa-lambai" then for _,n in ipairs{"kaki","badan","kepala"} do dasar[n]=L[n]:cel(t.fromFrame.frameNumber).image:clone() end end end
local tagawal={} for _,t in ipairs(s.tags) do tagawal[t.name]=t.fromFrame.frameNumber end
local layu=L.kepala:cel(tagawal.sedih).image:clone()
local rentang={} for i,t in ipairs(s.tags) do rentang[i]={t.fromFrame.frameNumber,t.toFrame.frameNumber} end
local function titik(im,X,Y,c) if c and X>=0 and X<32 and Y>=0 and Y<32 then im:drawPixel(X,Y,c) end end
function cap(im,x,y,rows) for j,r in ipairs(rows) do for i=1,#r do titik(im,x+i-1,y+j-1,C[r:sub(i,i)]) end end end
function cermin(rows) local o={} for i,r in ipairs(rows) do o[i]=r:reverse() end return o end
KEPAL={".00.","0630","0331","0110",".00."}
TAPAK={"..00..",".0660.","0a66a0","066660","06aa60","03aa30",".0000."}
K="999999999999999999"
M={
 biasa={"999449999999944999","994444999999444499","994444999999444499","999449999999944999"},
 atas={"994774999999477499","994444999999444499","999449999999944999",K},
 kedip={K,K,"994444999999444499",K},
 senang={"999449999999944999","994994999999499499","994994999999499499",K},
 lebar={"994444999999444499","944774499994477449","944444499994444449","994444999999444499"},
 kiri={"994444999999444499","977444499997744449","944444499994444449","994444999999444499"},
 kanan={"994444999999444499","944447799994444779","944444499994444449","994444999999444499"},
 jepit={"994999999999999499","999499999999994999","999949999999949999","999499999999994999"}, -- diisi ulang di bawah
 lemas={K,"944444499994444449","994444999999444499",K},
 lemah={K,K,"944444499994444449","994444999999444499"},
 sayu={"999994999999499999","999444999999444999","994477999999774499","994444999999444499"},
 lingkar={"994444999999444499","994994999999499499","994994999999499499","994444999999444499"},
 bintang={"999449999999944999","944774499994477449","994444999999444499","994994999999499499"},
}
M.jepit={"994499999999994499","999944999999449999","994499999999994499",K}
U={
 datar={K,"9aa999944449999aa9",K},
 o={"999999994499999999","9aa999949949999aa9","999999994499999999"},
 buka={"999999444444999999","9aa9994aaaa4999aa9","999999944449999999"},
 lidah={"999999444444999999","9aa9999aaaa9999aa9","9999999aaaa9999999"},
 lidah2={"999999444444999999","9aa9999aaaa9999aa9","99999999aa99999999"},
 kucing={K,"9aa999494494999aa9","999999949949999999"},
 gelombang={K,"9aa994994994999aa9","999949949949999999"},
 cemberut={K,"9aa999944449999aa9","999999499994999999"},
 kecil={K,"9aa999994499999aa9",K},
}
function muka(m,u) local o={".9999999999999999.",K} for _,r in ipairs(m) do o[#o+1]=r end for _,r in ipairs(u) do o[#o+1]=r end o[#o+1]=".9999999999999999." assert(#o==10,#o) for _,r in ipairs(o) do assert(#r==18,r) end return o end
local N={}
function f(tag,ms,o) N[#N+1]={tag=tag,ms=ms,o=o} end
local function lengan(im,x0,y0,x1,y1) local n=math.max(math.abs(x1-x0),math.abs(y1-y0),1) local P={}
  for i=0,n do P[#P+1]={math.floor(x0+(x1-x0)*i/n+.5),math.floor(y0+(y1-y0)*i/n+.5)} end
  for _,p in ipairs(P) do for _,d in ipairs{{1,0},{-1,0},{0,1},{0,-1}} do titik(im,p[1]+d[1],p[2]+d[2],C["0"]) end end
  for _,p in ipairs(P) do titik(im,p[1],p[2],C["1"]) end end
-- o: m={mata,mulut} atau layar={10 baris}, kx,ky geser kepala, by geser badan+kepala, kaki={rows,x,y},
--    ki/ka = {x,y,depan=bool,g=gambar} letak tangan kiri/kanan layar; bawaan: di samping badan
--    ex = {{lapisan,x,y,rows},...}; badan={rows,x,y}
function selesai()
  local awal,urut={},{}
  for _,q in ipairs(N) do
    local fr=s:newEmptyFrame(#s.frames+1) local n=fr.frameNumber fr.duration=q.ms/1000
    if not awal[q.tag] then awal[q.tag]={n,n} urut[#urut+1]=q.tag end awal[q.tag][2]=n
    local o=q.o local I={} for k in pairs(L) do I[k]=Image(32,32,ColorMode.RGB) end
    local kx,ky,by=o.kx or 0,o.ky or 0,o.by or 0 ky=ky+by
    if o.pose then for _,k in ipairs(o.jalan and {"kaki","badan","kepala"} or {"kaki","badan","tangan"}) do local c=L[k]:cel(tagawal[o.pose]+(o.jalan or 0)) if c then I[k]:drawImage(c.image,c.position) end end
    else I.badan:drawImage(dasar.badan,Point(0,by)) end if o.badan then cap(I.badan,o.badan[2],o.badan[3]+by,o.badan[1]) end
    if not o.jalan then I.kepala:drawImage(o.layu and layu or dasar.kepala,Point(kx,ky)) end
    if o.pose then elseif o.kaki then cap(I.kaki,o.kaki[2],o.kaki[3],o.kaki[1]) else I.kaki:drawImage(dasar.kaki,Point(0,0)) end
    cap(I.wajah,7+kx+(o.jalan and 2 or 0),8+ky,o.layar or muka(o.m[1],o.m[2]))
    for _,t in ipairs{{o.ki,9,7},{o.ka,22,21}} do local h=t[1]
      if h==nil and o.pose and not o.jalan then elseif h==nil then cap(I.tangan,t[3],22+by,KEPAL) elseif h then local g=h.g or KEPAL
        lengan(h.lengan_depan and I.wajah or I.tangan,t[2],23+by,h[1]+math.floor(#g[1]/2),h[2]+math.floor(#g/2)+(h[2]<20 and 1 or 0))
        cap(h.depan and I.wajah or I.tangan,h[1],h[2],g) end end
    for _,e in ipairs(o.ex or {}) do cap(I[e[1]],e[2],e[3],e[4]) end
    for k,l in pairs(L) do s:newCel(l,n,I[k],Point(0,0)) end
  end
  for i,t in ipairs(s.tags) do if rentang[i] then t.fromFrame=s.frames[rentang[i][1]] t.toFrame=s.frames[rentang[i][2]] end end
  for _,n in ipairs(urut) do for _,t in ipairs(s.tags) do assert(t.name~=n,"tag sudah ada: "..n) end local t=s:newTag(awal[n][1],awal[n][2]) t.name=n end
  s:saveAs(app.params.o)
end
