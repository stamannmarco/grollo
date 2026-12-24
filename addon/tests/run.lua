-- Rauchtest des Addons gegen einen WoW-API-Nachbau. Aufruf (aus addon/): lua5.1 tests/run.lua Grollo [deDE|enUS]
local dir, locale = arg[1], arg[2]
LOCALE = locale
dofile((arg[0]:gsub("run.lua$", "wowmock.lua")))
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
-- Ereignis an alle Frames, die es angemeldet haben (Core, Endgame, Kampflog)
local function fire(ev, ...)
  for _, f in ipairs(frames) do
    local e = rawget(f, "events")
    if e and e[ev] and f.scripts.OnEvent then f.scripts.OnEvent(f, ev, ...) end
  end
end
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
MONEY = 100000
MerchantFrame = stubObj("MerchantFrame"); MerchantFrame:Hide()
fire("MERCHANT_SHOW")
assert(REPAIRED == "own")
assert(not SOLD and not FORBIDDEN, "darf nicht sofort verkaufen")
MerchantFrame:Show(); runTimers()
assert(SOLD == 1 and not FORBIDDEN, "Plunder: " .. tostring(SOLD) .. "/" .. tostring(FORBIDDEN))
-- Fenster zu, bevor verkauft wurde: nichts tun
SOLDSLOTS, SOLD, REPAIRED = {}, nil, nil
MerchantFrame:Hide(); fire("MERCHANT_SHOW"); runTimers()
assert(not SOLD and not FORBIDDEN, "verkauft ohne offenes Fenster")
-- Leatrix Plus macht es auch: Grollo verkauft und repariert trotzdem, weist einmal darauf hin
LEATRIX = true; LeaPlusDB = { AutoSellJunk = "On", AutoRepairGear = "On" }; REPAIRED = nil
local before = #printed
MerchantFrame:Show(); fire("MERCHANT_SHOW"); runTimers()
assert(SOLD == 1 and REPAIRED == "own", "Grollo soll selbst verkaufen und reparieren")
local hints = 0
for i = before + 1, #printed do if printed[i]:find("Leatrix") then hints = hints + 1 end end
SOLDSLOTS = {}; fire("MERCHANT_SHOW"); runTimers()
for i = before + 1, #printed do if printed[i]:find("Leatrix") then hints = hints + 1 end end
assert(hints == 2, "Hinweis auf Leatrix genau einmal (gezählt in zwei Durchgängen): " .. hints)
LEATRIX, LeaPlusDB = nil, nil; SOLDSLOTS, SOLD = {}, nil
-- Meldung von WoW über einen blockierten Aufruf wird notiert
fire("ADDON_ACTION_FORBIDDEN", "Grollo", "UseContainerItem()")
fire("ADDON_ACTION_FORBIDDEN", "AnderesAddon", "CastSpellByName()")
assert(GrolloDB.blocked and #GrolloDB.blocked == 1 and GrolloDB.blocked[1].fn == "UseContainerItem()", "Blockade nicht notiert")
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
-- Eigene Erfassung: Stufenzeit, Kills, Quests, Tode, Dungeon-Lauf mit Boss, Ruf, IDs, Schlüssel
NOW = NOW + 120; fire("BAG_UPDATE_DELAYED"); runTimers()
assert(GrolloDB.levelSecs and GrolloDB.levelSecs[37], "keine Stufenzeit")
fire("CHAT_MSG_COMBAT_XP_GAIN", "Kobold stirbt, Ihr erhaltet 40 Erfahrung.")
fire("CHAT_MSG_COMBAT_XP_GAIN", "Ihr erhaltet 900 Erfahrung.")
fire("QUEST_TURNED_IN", 1384); fire("PLAYER_DEAD")
local sess = GrolloDB.sessions[#GrolloDB.sessions]
assert(sess.kills == 1 and sess.quests == 1 and sess.deaths == 1, "Sitzungszähler: " .. tostring(sess.kills) .. "/" .. tostring(sess.quests))
INSTANCE = "Schwarzfelstiefen"; fire("ZONE_CHANGED_NEW_AREA"); runTimers()
assert(GrolloDB.run and GrolloDB.run.name == "Schwarzfelstiefen", "Lauf nicht begonnen")
fire("CHAT_MSG_COMBAT_XP_GAIN", "Dunkeleisenwache stirbt, Ihr erhaltet 120 Erfahrung.")
fire("CHAT_MSG_COMBAT_XP_GAIN", "Dunkeleisenwache stirbt, Ihr erhaltet 120 Erfahrung.")
fire("ENCOUNTER_END", 227, "Imperator Dagran Thaurissan", 1, 5, 1)
NOW = NOW + 1500; MONEY = 150000; INSTANCE = nil; fire("ZONE_CHANGED_NEW_AREA"); runTimers()
assert(GrolloDB.run and GrolloDB.run.outside, "Lauf sollte noch offen sein (Geisterlauf)")
NOW = NOW + 700; fire("ZONE_CHANGED_NEW_AREA"); runTimers()
local d = GrolloDB.dungeons and GrolloDB.dungeons["Schwarzfelstiefen"]
assert(d and d.runs == 1 and d.kills == 2 and d.bosses["Imperator Dagran Thaurissan"] and d.secs == 1500, "Dungeon-Lauf: " .. tostring(d and d.secs))
assert(not GrolloDB.run, "Lauf nicht abgeschlossen")
ns.SaveAndReload()
assert(GrolloDB.reputation and #GrolloDB.reputation == 2, "Ruf: " .. tostring(GrolloDB.reputation and #GrolloDB.reputation))
assert(FACTIONS[3].isCollapsed, "eingeklappte Gruppe nicht wieder eingeklappt")
assert(GrolloDB.lockouts[1].name == "Onyxias Hort" and GrolloDB.keys["16309"] == 1 and GrolloDB.currencies[1].max == 250)
assert(GrolloDB.mounts and #GrolloDB.mounts.have == 1 and #GrolloDB.mounts.missing == 1 and GrolloDB.mounts.total == 2, "Reittiere")
assert(GrolloDB.mounts.missing[1].source == "Händler: Ogunaro\nOrgrimmar", "Quelltext: " .. tostring(GrolloDB.mounts.missing[1].source))
assert(GrolloDB.companions and GrolloDB.companions.owned == 1 and GrolloDB.companions.have[1].display == 9041, "Haustiere")
assert(not FORBIDDEN_EVENTS, "Kampflog angemeldet: das blockiert WoW")
-- rote Tooltip-Zeilen (nicht tragbar) werden bei Ausrüstung mitgespeichert
MOCK_TIP = { [2] = { "Kopf  |  Kette", true }, [3] = { "Benötigt Stufe 44", true } }
NOW = NOW + 120; fire("BAG_UPDATE_DELAYED"); runTimers()
do
  local it = GrolloDB.bags[1].items[1]
  assert(it.red and #it.red == 2 and it.red[1] == "Kopf  |  Kette", "rote Zeilen fehlen")
end
MOCK_TIP = nil
-- Upgrade-Hinweis im Spiel: gleiche Gewichte wie die App, nicht nach Gegenstandsstufe
do
  local fake = { character = { classToken = "WARLOCK", level = 43 },
    equipment = { { slotId = 15, stats = { ITEM_MOD_INTELLECT_SHORT = 9, ITEM_MOD_SPELL_DAMAGE_DONE_SHORT = 4, ITEM_MOD_SPELL_HEALING_DONE_SHORT = 11, ITEM_MOD_MANA_REGENERATION_SHORT = 4 } } },
    bags = { { items = { { link = "|Hitem:9001|h", equipLoc = "INVTYPE_CLOAK", minLevel = 0, ilvl = 60, red = {}, stats = { ITEM_MOD_SPIRIT_SHORT = 9, ITEM_MOD_STAMINA_SHORT = 4 } } } } } }
  ns.CheckUpgrades(fake) -- erster Lauf merkt sich nur, was schon da ist
  local before = #printed
  fake.bags[1].items[2] = { link = "|Hitem:9002|h", equipLoc = "INVTYPE_CLOAK", minLevel = 0, ilvl = 70, red = {}, stats = { ITEM_MOD_SPIRIT_SHORT = 10, ITEM_MOD_STAMINA_SHORT = 5 } }
  fake.bags[1].items[3] = { link = "|Hitem:9003|h", equipLoc = "INVTYPE_CLOAK", minLevel = 0, ilvl = 40, red = {}, stats = { ITEM_MOD_SHADOW_DAMAGE_DONE_SHORT = 15 } }
  fake.bags[1].items[4] = { link = "|Hitem:9004|h", equipLoc = "INVTYPE_CLOAK", minLevel = 0, ilvl = 40, red = { "Leder" }, stats = { ITEM_MOD_SPELL_DAMAGE_DONE_SHORT = 30 } }
  ns.CheckUpgrades(fake)
  local hits = {}
  for i = before + 1, #printed do for id in printed[i]:gmatch("item:(%d+)") do hits[#hits + 1] = id end end
  assert(#hits == 1 and hits[1] == "9003", "Upgrade-Hinweise: " .. table.concat(hits, ","))
end
-- Reit-Tipp: Teufelsross steht im Reittier-Journal, nicht im Zauberbuch
do
  local db = GrolloDB
  local saved = { db.character.level, db.character.classToken, db.mounts }
  db.character.level, db.character.classToken, db.mounts = 41, "WARLOCK", { have = {} }
  local function tipWith(text) for _, t in ipairs(ns.TipsList()) do if t:find(text, 1, true) then return true end end return false end
  assert(tipWith(ns.L.mountQuest), "Hexer 41 ohne Reittier: Tipp fehlt")
  db.mounts = { have = { { spell = 5784, name = "Teufelsross beschwören" } } }
  assert(not tipWith(ns.L.mountQuest), "Teufelsross im Journal: Tipp darf nicht kommen")
  db.character.level, db.character.classToken, db.mounts = saved[1], saved[2], saved[3]
end
-- Auktionshaus: Knopf, Scan, bester Preis, Materialpreis, Wartezeit, Abbruch beim Schließen
do
  AuctionHouseFrame = stubObj("AuctionHouseFrame")
  fire("AUCTION_HOUSE_SHOW"); runTimers()
  assert(GrolloAuctionButton and GrolloAuctionButton:IsShown(), "AH-Knopf fehlt")
  MOCK_TIP = { [2] = { "Kopf", false } }
  GrolloAuctionButton.scripts.OnClick()
  assert(REPLICATED == 1, "AH nicht gefragt")
  timers = {} -- die Wartezeit-Abfrage (60 s) hier nicht auslösen
  fire("REPLICATE_ITEM_LIST_UPDATE"); runTimers()
  local ah = GrolloDB.ah
  assert(ah and ah.auctions == 4, "AH nicht gespeichert")
  assert(#ah.items == 1 and ah.items[1].id == 3001 and ah.items[1].buyout == 50000, "falscher Fund oder Preis: " .. #ah.items)
  assert(ah.prices[11176] == 200, "Stückpreis")
  assert(ns.dirty.ah, "AH nicht als neu markiert")
  fire("REPLICATE_ITEM_LIST_UPDATE"); assert(GrolloDB.ah == ah, "fremder Scan darf nichts ändern")
  GrolloAuctionButton.scripts.OnClick(); assert(REPLICATED == 1, "Wartezeit nicht beachtet")
  NOW = NOW + 1000; GrolloAuctionButton.scripts.OnClick(); assert(REPLICATED == 2)
  fire("AUCTION_HOUSE_CLOSED"); runTimers()
  assert(GrolloDB.ah == ah, "abgebrochener Scan darf den alten Stand nicht löschen")
  NOW = NOW + 1000; GrolloAuctionButton.scripts.OnClick(); assert(REPLICATED == 3, "nach Abbruch kein neuer Scan")
  fire("AUCTION_HOUSE_CLOSED"); MOCK_TIP = nil
end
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
rawprint("OK " .. (locale or "deDE") .. " · Ausgaben: " .. #printed .. " · offen: " .. ns.dirtyText())
for i = 1, math.min(#printed, 6) do rawprint("  " .. printed[i]) end
