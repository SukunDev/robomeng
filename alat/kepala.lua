-- Tulis letak kepala di tiap frame ke JSON, untuk menempelkan aksesori: [tengah, puncak, lebar], atau null
-- bila kepalanya tidak terlihat atau sudah memakai sesuatu.
local s = app.open(app.params.f)
local kepala
for _, l in ipairs(s.layers) do if l.name == "kepala" then kepala = l end end
local tertutup = { "^pesta%-", "^musik%-pasang", "^musik%-lepas", "^joget%-", "^sukses%-piala",
  "^ingat%-weker", "^ingat%-papan", "^santai%-harta", "^payung", "^kejar%-terkam",
  "^angkat%-", "^seret%-", "^gantung%-kelelawar", "^silau%-payung" }
local lewati = {}
for _, t in ipairs(s.tags) do
  for _, pola in ipairs(tertutup) do
    if t.name:find(pola) then
      for n = t.fromFrame.frameNumber, t.toFrame.frameNumber do lewati[n] = true end
    end
  end
end
-- Di sini hanya ujung kepalanya yang tampak, jadi lebarnya tidak bisa diukur.
local terpotong = {}
for _, t in ipairs(s.tags) do
  local mengintip = t.name == "intip" or t.name == "muncul-panjat"
  if mengintip or t.name:find("^portal%-") then
    for n = t.fromFrame.frameNumber, t.toFrame.frameNumber do
      terpotong[n] = mengintip and "intip" or "portal"
    end
  end
end
-- Hanya di sini kepalanya bisa tertutup benda di depannya.
local bisa_tertutup = {}
for _, t in ipairs(s.tags) do
  if t.name:find("^asap%-") or t.name:find("^pintu%-") then
    for n = t.fromFrame.frameNumber, t.toFrame.frameNumber do bisa_tertutup[n] = true end
  end
end
local UTUH = 24
local hasil = {}
for n = 1, #s.frames do
  local cel, isi = kepala:cel(n), "null"
  if cel and not lewati[n] then
    local ox, oy = cel.position.x, cel.position.y
    local function ada(x, y)
      return x >= ox and y >= oy and x < ox + cel.image.width and y < oy + cel.image.height
        and app.pixelColor.rgbaA(cel.image:getPixel(x - ox, y - oy)) > 0
    end
    local kiri, kanan, atas, bawah, puncak = 99, -1, nil, nil, nil
    for y = 0, 31 do
      local a, b = 99, -1
      for x = 0, 31 do if ada(x, y) then a = math.min(a, x) b = math.max(b, x) end end
      if b >= 0 then
        atas, bawah = atas or y, y
        -- Baris telinga juga lebar, tetapi di tengahnya kosong.
        if not puncak and b - a >= 11 and ada((a + b) // 2, y) then puncak = y end
        kiri, kanan = math.min(kiri, a), math.max(kanan, b)
      end
    end
    local tenggelam = atas and bawah < 31 and bawah - atas < 4
    if atas and not tenggelam then
      local gambar = Image(s.spec)
      gambar:drawSprite(s, n)
      local lebar = kanan - kiri + 1
      local tengah = (kiri + kanan + 1) // 2
      if terpotong[n] then
        lebar, puncak = UTUH, atas + 3
        -- Saat mengintip, telinga dan dahinya digambar di lapisan lain.
        if terpotong[n] == "intip" then
          puncak = 0
          while puncak < 31 and app.pixelColor.rgbaA(gambar:getPixel(tengah, puncak)) == 0 do
            puncak = puncak + 1
          end
        end
      elseif kiri == 0 and lebar < UTUH then
        lebar, tengah = UTUH, kanan + 1 - UTUH // 2
      elseif kanan == 31 and lebar < UTUH then
        lebar, tengah = UTUH, kiri + UTUH // 2
      end
      puncak = puncak or atas + 3
      -- Puncaknya bisa tertutup asap atau benda lain.
      local tampak, semua = 0, 0
      for y = puncak, math.min(puncak + 2, 31) do
        for x = math.max(tengah - 5, 0), math.min(tengah + 5, 31) do
          if ada(x, y) then
            semua = semua + 1
            if gambar:getPixel(x, y) == cel.image:getPixel(x - ox, y - oy) then tampak = tampak + 1 end
          end
        end
      end
      if not bisa_tertutup[n] or tampak >= semua * 0.7 then
        isi = string.format("[%d,%d,%d]", tengah, puncak, math.min(lebar, UTUH))
      end
    end
  end
  hasil[n] = isi
end
local f = io.open(app.params.o, "w")
f:write("[" .. table.concat(hasil, ",") .. "]\n")
f:close()
