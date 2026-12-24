-- Grollo: Ereignisse, Zeitplan der Scans, Speichern für die App, Befehle.
local addonName, ns = ...
local L = ns.L

-- ---------------------------------------------------------------- was ist seit dem letzten Schreiben anders?
-- Nach dem ersten Scan der Sitzung entspricht der Stand dem, was auf der Platte liegt (WoW hat beim
-- Ausloggen/Neuladen zuletzt geschrieben). Spätere Scans werden je Bereich damit verglichen.
local baseline
local function sig(db)
  local s = {}
  local ch = db.character or {}
  s.level = tostring(ch.level)
  s.gold = tostring(ch.moneyCopper)
  local t = {}
  for _, e in ipairs(db.equipment or {}) do t[#t + 1] = tostring(e.id or 0) end
  s.gear = table.concat(t, ",")
  t = {}
  for _, b in ipairs(db.bags or {}) do for _, it in ipairs(b.items or {}) do t[#t + 1] = (it.id or 0) .. "x" .. (it.count or 1) end end
  s.bags = table.concat(t, ",")
  t = {}
  for _, q in ipairs(db.quests or {}) do t[#t + 1] = tostring(q.questID or q.title) .. (q.complete and "!" or "") end
  s.quests = table.concat(t, ",")
  local n = 0
  for _, tr in ipairs((db.talents and db.talents.traits and db.talents.traits.trees) or {}) do
    for _, node in ipairs(tr.nodes or {}) do n = n + (node.activeRank or 0) end
  end
  s.talents = tostring(n)
  t = {}
  for _, sp in ipairs(db.spells or {}) do t[#t + 1] = tostring(sp.spellID or sp.name) end
  s.spells = table.concat(t, ",")
  t = {}
  for _, sk in ipairs(db.skills or {}) do t[#t + 1] = tostring(sk.name) .. (sk.rank or 0) end
  s.skills = table.concat(t, ",")
  s.zone = tostring(db.position and db.position.map)
  s.pet = tostring(db.activePet)
  t = {}
  for _, a in ipairs(db.actionbars or {}) do t[#t + 1] = a.slot .. ":" .. tostring(a.id) end
  s.bars = table.concat(t, ",")
  return s
end

local function compare(db)
  local now = sig(db)
  if not baseline then baseline = now; return end
  for k, v in pairs(now) do
    if baseline[k] ~= v then ns.markDirty(k) end
  end
end

-- ---------------------------------------------------------------- Scans
local pending, bankOpen, loginPending = false, false, false
local function schedule(reason)
  if pending then return end
  pending = true
  C_Timer.After(2, function()
    pending = false
    -- im Kampf nicht scannen (kein Ruckeln), danach nachholen
    if InCombatLockdown() then schedule(reason); return end
    ns.Snapshot(reason)
    local db = ns.db()
    ns.run("position", ns.ScanPosition, db)
    ns.run("leveltime", ns.TickLevelTime, db)
    ns.run("session", ns.TrackSession, db, loginPending); loginPending = false
    ns.run("instance", ns.CheckInstance)
    ns.run("keys", ns.ScanKeys, db)
    ns.run("pvp", ns.ScanPvP, db)
    ns.run("currencies", ns.ScanCurrencies, db)
    ns.run("upgrades", ns.CheckUpgrades, db)
    if bankOpen then ns.SnapshotBank() end
    compare(db)
    ns.ready = true
    ns.RefreshTips()
    if ns.SyncOptions then ns.SyncOptions() end
  end)
end

function ns.ScanNow()
  ns.Snapshot("manual")
  local db = ns.db()
  ns.run("position", ns.ScanPosition, db)
  ns.SnapshotLook(true)
  compare(db)
  ns.RefreshTips()
  local n = 0
  for _ in pairs(ns.errors) do n = n + 1 end
  ns.print(L.scanned:format(n > 0 and L.scanErrors:format(n) or ""))
end

-- Daten auf die Platte bringen: geht nur über das Neuladen der Oberfläche
function ns.SaveAndReload()
  if InCombatLockdown() then ns.print(L.inCombat); return end
  ns.Snapshot("save")
  local db = ns.db()
  ns.run("position", ns.ScanPosition, db)
  ns.run("leveltime", ns.TickLevelTime, db)
  ns.run("session", ns.TrackSession, db, false)
  ns.run("instance", ns.CheckInstance)
  ns.run("reputation", ns.ScanReputation, db)
  ns.run("lockouts", ns.ScanLockouts, db)
  ns.run("keys", ns.ScanKeys, db)
  ns.run("pvp", ns.ScanPvP, db)
  ns.run("currencies", ns.ScanCurrencies, db)
  ns.run("collections", ns.ScanCollections, db)
  ns.SnapshotLook(true)
  ns.opt().lastSave = time()
  ns.print(L.saving)
  ReloadUI()
end

-- ---------------------------------------------------------------- Ereignisse
local f = CreateFrame("Frame")
local SCAN_EVENTS = { "PLAYER_ENTERING_WORLD", "BAG_UPDATE_DELAYED", "PLAYER_EQUIPMENT_CHANGED",
  "CHARACTER_POINTS_CHANGED", "TRAIT_CONFIG_UPDATED", "TRAIT_NODE_CHANGED", "PLAYER_LEVEL_UP",
  "PLAYER_MONEY", "SKILL_LINES_CHANGED", "QUEST_LOG_UPDATE", "SPELLS_CHANGED", "LEARNED_SPELL_IN_TAB",
  "UNIT_PET", "PET_BAR_UPDATE", "ACTIONBAR_SLOT_CHANGED", "UPDATE_MACROS", "ZONE_CHANGED_NEW_AREA",
  "PLAYERBANKSLOTS_CHANGED" }
local OTHER_EVENTS = { "ADDON_LOADED", "PLAYER_LOGIN", "PLAYER_LOGOUT", "BANKFRAME_OPENED", "BANKFRAME_CLOSED",
  "TRADE_SKILL_SHOW", "TRADE_SKILL_LIST_UPDATE", "TRADE_SKILL_DATA_SOURCE_CHANGED", "NEW_RECIPE_LEARNED",
  "TRAINER_SHOW", "TRAINER_UPDATE", "BARBER_SHOP_OPEN", "BARBER_SHOP_APPEARANCE_APPLIED", "BARBER_SHOP_RESULT",
  "MERCHANT_SHOW", "MERCHANT_CLOSED", "ADDON_ACTION_FORBIDDEN", "ADDON_ACTION_BLOCKED", "QUEST_DETAIL", "QUEST_PROGRESS", "QUEST_COMPLETE", "QUEST_GREETING", "GOSSIP_SHOW",
  "AUCTION_HOUSE_SHOW", "AUCTION_HOUSE_CLOSED", "REPLICATE_ITEM_LIST_UPDATE" }
for _, list in ipairs({ SCAN_EVENTS, OTHER_EVENTS }) do
  for _, e in ipairs(list) do pcall(f.RegisterEvent, f, e) end
end

-- WoW meldet, wenn ein Addon etwas Geschütztes aufruft. Betrifft es Grollo: Funktion und Schritt merken
-- (für die Fehlersuche) und einmal im Chat nennen.
local warned = {}
local function onBlocked(event, who, fn)
  if who ~= addonName then return end
  fn = tostring(fn or "?")
  local db = ns.db()
  db.blocked = db.blocked or {}
  db.blocked[#db.blocked + 1] = { t = time(), event = event, fn = fn, step = ns.active, zone = ns.call(GetRealZoneText) }
  while #db.blocked > 20 do table.remove(db.blocked, 1) end
  if not warned[fn] then warned[fn] = true; ns.print(L.blocked:format(fn, ns.active or "?")) end
end

f:SetScript("OnEvent", function(_, event, arg1, arg2)
  if event == "ADDON_LOADED" then
    if arg1 == addonName then ns.opt(); ns.db() end
  elseif event == "PLAYER_LOGIN" then
    ns.run("minimap", ns.InitMinimap)
    ns.run("settings", ns.RegisterBlizzardOptions)
    if ns.opt().tips then ns.ShowTips(true) end
  elseif event == "PLAYER_LOGOUT" then
    ns.opt().lastSave = time() -- beim Ausloggen schreibt WoW die Daten
  elseif event == "MERCHANT_SHOW" then
    ns.run("merchant", ns.OnMerchant)
  elseif event == "MERCHANT_CLOSED" then
    ns.StopSelling()
  elseif event == "AUCTION_HOUSE_SHOW" then
    C_Timer.After(0.2, function() ns.run("ah", ns.OnAuctionShow) end)
  elseif event == "AUCTION_HOUSE_CLOSED" then
    ns.OnAuctionClosed()
  elseif event == "REPLICATE_ITEM_LIST_UPDATE" then
    ns.run("ah", ns.OnAuctionList)
  elseif event == "ADDON_ACTION_FORBIDDEN" or event == "ADDON_ACTION_BLOCKED" then
    onBlocked(event, arg1, arg2)
  elseif event == "PLAYER_LEVEL_UP" then
    ns.run("levelup", ns.OnLevelUp, arg1)
    schedule(event)
  elseif event == "PLAYER_ENTERING_WORLD" then
    if arg1 then loginPending = true end -- isInitialLogin
    if RequestRaidInfo then pcall(RequestRaidInfo) end
    schedule(event)
  elseif event == "BANKFRAME_OPENED" then
    bankOpen = true; ns.SnapshotBank()
  elseif event == "BANKFRAME_CLOSED" then
    bankOpen = false
  elseif event:find("^TRADE_SKILL") or event == "NEW_RECIPE_LEARNED" then
    ns.ScheduleRecipes()
  elseif event == "TRAINER_SHOW" or event == "TRAINER_UPDATE" then
    C_Timer.After(0.5, function() ns.run("trainer", ns.SnapshotTrainer) end)
  elseif event:find("^BARBER_SHOP") then
    C_Timer.After(0.5, function() ns.SnapshotLook(false) end)
  elseif event == "QUEST_DETAIL" or event == "QUEST_PROGRESS" or event == "QUEST_COMPLETE"
      or event == "QUEST_GREETING" or event == "GOSSIP_SHOW" then
    ns.run("quests_auto", ns.OnQuestEvent, event)
  else
    schedule(event)
  end
end)

-- ---------------------------------------------------------------- Befehle
SLASH_GROLLO1 = "/grollo"
SlashCmdList.GROLLO = function(msg)
  msg = strtrim((msg or ""):lower())
  if msg == "" or msg == "optionen" or msg == "options" or msg == "config" then ns.ToggleOptions(); return end
  if msg == "speichern" or msg == "save" or msg == "reload" then ns.SaveAndReload(); return end
  if msg == "scan" or msg == "aktualisieren" or msg == "refresh" then ns.ScanNow(); return end
  if msg == "tipps" or msg == "tips" then ns.ToggleTips(); return end
  if msg == "minimap" then ns.SetMinimapShown(not ns.opt().minimap); return end
  if msg == "hilfe" or msg == "help" or msg == "?" then ns.print(L.help); return end
  -- Schalter wie früher: verkaufen/sell, reparieren/repair, meldungen/notify + an/on/aus/off
  local key, val = msg:match("^(%S+)%s+(%S+)$")
  local keys = { verkaufen = "sell", sell = "sell", reparieren = "repair", repair = "repair", meldungen = "notify", notify = "notify" }
  local labels = { sell = L.sSell, repair = L.sRepair, notify = L.sNotify }
  if key and keys[key] and (val == "an" or val == "on" or val == "aus" or val == "off") then
    local on = (val == "an" or val == "on")
    ns.opt()[keys[key]] = on
    ns.print(L.setting:format(labels[keys[key]], on and L.on or L.off))
    if ns.SyncOptions then ns.SyncOptions() end
    return
  end
  ns.print(L.help)
end

-- ---------------------------------------------------------------- Addon-Menü (Kompass-Symbol an der Minimap)
function Grollo_OnAddonCompartmentClick(_, mouse) ns.MinimapClick(mouse) end
function Grollo_OnAddonCompartmentEnter(_, frame)
  GameTooltip:SetOwner(frame, "ANCHOR_LEFT")
  ns.FillTooltip(GameTooltip)
  GameTooltip:Show()
end
function Grollo_OnAddonCompartmentLeave() GameTooltip:Hide() end
