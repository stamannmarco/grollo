-- Rauchtest des Addons gegen einen WoW-API-Nachbau. Aufruf (aus addon/): lua5.1 tests/run.lua Grollo [deDE|enUS] [ldb]
local dir, locale, withLDB = arg[1], arg[2], arg[3]
LOCALE = locale
dofile((arg[0]:gsub("run.lua$", "wowmock.lua")))
if withLDB == "ldb" then
  local reg = {}
  local libs = {
    ["LibDataBroker-1.1"] = { NewDataObject = function(self, name, obj) LDB_OBJ = obj; return obj end },
    ["LibDBIcon-1.0"] = { Register = function(self, name, obj, db) reg[name] = stubObj("ldbbtn") end, GetMinimapButton = function(self, n) return reg[n] end,
      Show = function() LDB_SHOWN = true end, Hide = function() LDB_SHOWN = false end },
  }
  LibStub = function(name, silent) return libs[name] end
end
local ns = {}
for line in io.lines(dir .. "/Grollo.toc") do
  if line:match("%.lua$") then
    local chunk = assert(loadfile(dir .. "/" .. line))
    chunk("Grollo", ns)
  end
end
local core
for _, f in ipairs(frames) do local ev = rawget(f, "events"); if ev and ev.PLAYER_LOGIN then core = f end end
assert(core, "Ereignis-Frame fehlt")
local function fire(ev, ...) core.scripts.OnEvent(core, ev, ...) end
fire("ADDON_LOADED", "Grollo")
fire("PLAYER_LOGIN")
fire("PLAYER_ENTERING_WORLD", true)
runTimers()
assert(GrolloDB.character.name == "Testo", "Charakter nicht gescannt")
assert(GrolloDB.stats.str == 12, "Werte nicht sprachneutral")
assert(GrolloDB.equipment[1].slotKey == "HEADSLOT")
assert(GrolloDB.version == 7)
assert(not ns.isDirty(), "nach erstem Scan darf nichts offen sein")
-- Änderung: Stufe + Gold
LEVEL, MONEY = 37, 999
fire("PLAYER_LEVEL_UP", 37)
runTimers()
assert(ns.dirty.level and ns.dirty.gold, "Änderung nicht erkannt: " .. ns.dirtyText())
-- Lehrer, Bank, Barbier
fire("TRAINER_SHOW"); fire("BANKFRAME_OPENED"); fire("BARBER_SHOP_OPEN"); runTimers()
assert(GrolloDB.trainers and GrolloDB.look and GrolloDB.bank, "t=" .. tostring(GrolloDB.trainers) .. " l=" .. tostring(GrolloDB.look) .. " b=" .. tostring(GrolloDB.bank))
-- Händler
MONEY = 100000; fire("MERCHANT_SHOW")
assert(REPAIRED == "own")
-- Quest-Automatik aus: nichts passiert
fire("QUEST_DETAIL"); assert(not ACCEPTED)
GrolloOptions.questAccept, GrolloOptions.questTurnIn = true, true
fire("QUEST_DETAIL"); assert(ACCEPTED == 1)
SHIFT = true; fire("QUEST_DETAIL"); assert(ACCEPTED == 1, "Umschalt pausiert nicht"); SHIFT = false
fire("QUEST_PROGRESS"); assert(COMPLETED == 1)
CHOICES = 2; fire("QUEST_COMPLETE"); assert(REWARDED == nil, "darf bei Wahl nicht wählen")
CHOICES = 1; fire("QUEST_COMPLETE"); assert(REWARDED == 1)
fire("GOSSIP_SHOW"); assert(GOSSIP_ACTIVE == 5)
-- Minimap: Rechtsklick öffnet Optionen, Strg = Tipps, Umschalt = Scan, Links = Neuladen
ns.MinimapClick("RightButton")
assert(GrolloOptionsFrame and GrolloOptionsFrame:IsShown(), "Optionen nicht offen")
CTRL = true; ns.MinimapClick("LeftButton"); CTRL = false
SHIFT = true; ns.MinimapClick("LeftButton"); SHIFT = false
ns.MinimapClick("LeftButton")
assert(reloaded == 1, "kein ReloadUI")
assert(GrolloOptions.lastSave)
-- Tooltip füllen
local tt = stubObj("tt"); local lines = {}
tt.AddLine = function(_, t) lines[#lines+1] = t end
ns.FillTooltip(tt)
assert(#lines >= 6)
-- Befehle
SlashCmdList.GROLLO("hilfe"); SlashCmdList.GROLLO("verkaufen aus"); assert(GrolloOptions.sell == false)
SlashCmdList.GROLLO("minimap"); SlashCmdList.GROLLO("tipps"); SlashCmdList.GROLLO("")
Grollo_OnAddonCompartmentEnter("Grollo", stubObj("menu")); Grollo_OnAddonCompartmentClick("Grollo", "RightButton")
assert(SETTINGS_REG, "nicht in den Spiel-Einstellungen")
for _, p in ipairs(printed) do assert(not p:lower():find("claude"), "Claude im Text: " .. p) end
rawprint("OK " .. (locale or "deDE") .. (withLDB and " ldb" or "") .. " · Ausgaben: " .. #printed .. " · offen: " .. ns.dirtyText())
for i = 1, math.min(#printed, 6) do rawprint("  " .. printed[i]) end
