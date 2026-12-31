-- Tulis letak kepala di tiap frame ke JSON, untuk menempelkan aksesori: [tengah, puncak], atau null
-- bila kepalanya tidak utuh, sedang diperkecil, atau sudah memakai sesuatu.
local s = app.open(app.params.f)
local kepala
for _, l in ipairs(s.layers) do if l.name == "kepala" then kepala = l end end
local tertutup = { "^pesta%-", "^musik%-pasang", "^musik%-lepas", "^joget%-", "^sukses%-piala",
  "^ingat%-weker", "^ingat%-papan", "^santai%-harta", "^payung", "^kejar%-terkam",
  "^angkat%-", "^seret%-", "^gantung%-kelelawar", "^asap%-", "^silau%-payung" }
local lewati = {}
for _, t in ipairs(s.tags) do
  for _, pola in ipairs(tertutup) do
    if t.name:find(pola) then
      for n = t.fromFrame.frameNumber, t.toFrame.frameNumber do lewati[n] = true end
    end
  end
end
local hasil = {}
for n = 1, #s.frames do
  local cel, isi = kepala:cel(n), "null"
  if cel and not lewati[n] then
    local kiri, kanan, puncak = 99, -1, nil
    for y = 0, cel.image.height - 1 do
      local a, b = 99, -1
      for x = 0, cel.image.width - 1 do
        if app.pixelColor.rgbaA(cel.image:getPixel(x, y)) > 0 then a = math.min(a, x) b = math.max(b, x) end
      end
      local penuh = b - a >= 13
      -- Baris telinga juga lebar, tetapi di tengahnya kosong.
      if penuh then
        local tengah = cel.image:getPixel((a + b) // 2, y)
        penuh = app.pixelColor.rgbaA(tengah) > 0
      end
      if penuh and not puncak then puncak = y end
      kiri, kanan = math.min(kiri, a), math.max(kanan, b)
    end
    local lebar = kanan - kiri + 1
    if puncak and lebar >= 22 and lebar <= 28 then
      isi = string.format("[%d,%d]", cel.position.x + (kiri + kanan + 1) // 2, cel.position.y + puncak)
    end
  end
  hasil[n] = isi
end
local f = io.open(app.params.o, "w")
f:write("[" .. table.concat(hasil, ",") .. "]\n")
f:close()
