-- Grollo: eigene Erfassung ohne Fremd-Addons (Stufenzeiten, Kills, Dungeon-Läufe) und Endgame-Daten
-- (Ruf, Raid-IDs, Währungen, PvP-Rang, Schlüssel). Alles landet in GrolloDB und wird von der App gelesen.
local _, ns = ...
local S, ST, call = ns.S, ns.ST, ns.call

-- ---------------------------------------------------------------- Ruf
-- neue API (C_Reputation, ab 11.0) und alte (GetFactionInfo) beide unterstützen
local function factionAt(i)
  local R = C_Reputation
  if R and R.GetFactionDataByIndex then
    local d = ST(call(R.GetFactionDataByIndex, i))
    if not d then return nil end
    return { name = S(d.name), id = S(d.factionID), standing = S(d.reaction), min = S(d.currentReactionThreshold),
      max = S(d.nextReactionThreshold), value = S(d.currentStanding), header = S(d.isHeader), collapsed = S(d.isCollapsed),
      hasRep = S(d.isHeaderWithRep), child = S(d.isChild), war = S(d.atWarWith) }
  end
  if GetFactionInfo then
    local name, _, standing, min, max, value, war, _, header, collapsed, hasRep, _, child, id = call(GetFactionInfo, i)
    if not name then return nil end
    return { name = name, id = id, standing = standing, min = min, max = max, value = value, header = header,
      collapsed = collapsed, hasRep = hasRep, child = child, war = war }
  end
end

local function numFactions()
  if C_Reputation and C_Reputation.GetNumFactions then return call(C_Reputation.GetNumFactions) or 0 end
  return call(GetNumFactions) or 0
end

local function setCollapsed(i, collapse)
  local R = C_Reputation
  local fn = collapse and ((R and R.CollapseFactionHeader) or CollapseFactionHeader) or ((R and R.ExpandFactionHeader) or ExpandFactionHeader)
  call(fn, i)
end

function ns.ScanReputation(db)
  -- eingeklappte Gruppen kurz aufklappen (sonst fehlen ihre Fraktionen) und danach wieder einklappen
  local reopened = {}
  local i = 1
  while i <= numFactions() and i < 400 do
    local f = factionAt(i)
    if f and f.header and f.collapsed and f.name then reopened[#reopened + 1] = f.name; setCollapsed(i, false) end
    i = i + 1
  end
  local out, group = {}, nil
  for k = 1, numFactions() do
    local f = factionAt(k)
    if f and f.name then
      if f.header and not f.hasRep then group = f.name
      elseif f.standing and f.max then
        out[#out + 1] = { name = f.name, id = f.id, standing = f.standing, min = f.min, max = f.max, value = f.value, group = group, war = f.war or nil }
      end
    end
  end
  -- von unten nach oben wieder einklappen, damit die Indizes stimmen
  for k = numFactions(), 1, -1 do
    local f = factionAt(k)
    if f and f.header and f.name and tContains(reopened, f.name) then setCollapsed(k, true) end
  end
  if #out > 0 then db.reputation = out; db.reputationUpdated = time() end
end

-- ---------------------------------------------------------------- Raid- und Dungeon-IDs
function ns.ScanLockouts(db)
  local n = call(GetNumSavedInstances)
  if not n then return end
  local out = {}
  for i = 1, n do
    local name, _, reset, _, locked, extended, _, isRaid, maxPlayers, diffName, numEnc, encProg = call(GetSavedInstanceInfo, i)
    if name and (locked or extended) then
      out[#out + 1] = { name = name, resetAt = reset and (time() + reset) or nil, raid = isRaid and true or false,
        players = maxPlayers, difficulty = diffName, bosses = numEnc, killed = encProg }
    end
  end
  db.lockouts = out
  db.lockoutsUpdated = time()
end

-- ---------------------------------------------------------------- Währungen (z. B. Tarnished Undermine Real)
function ns.ScanCurrencies(db)
  local C = C_CurrencyInfo
  if not (C and C.GetCurrencyListSize and C.GetCurrencyListInfo) then return end
  local out = {}
  for i = 1, (call(C.GetCurrencyListSize) or 0) do
    local c = ST(call(C.GetCurrencyListInfo, i))
    if c and not S(c.isHeader) and S(c.name) then
      out[#out + 1] = { name = S(c.name), amount = S(c.quantity), max = S(c.maxQuantity), icon = S(c.iconFileID) }
    end
  end
  db.currencies = out
end

-- ---------------------------------------------------------------- PvP-Rang (Ehrensystem)
function ns.ScanPvP(db)
  local rank = call(UnitPVPRank, "player")
  if rank == nil then return end
  local name = rank > 0 and call(GetPVPRankInfo, rank) or nil
  local progress = call(GetPVPRankProgress)
  local hk = call(GetPVPLifetimeStats)
  db.pvp = { rank = rank, name = name, progress = progress, lifetimeHK = hk }
end

-- ---------------------------------------------------------------- Schlüssel und Zugänge (Item-IDs, sprachunabhängig)
local KEYS = {
  16309, -- Drachenfeuer-Amulett (Onyxias Hort)
  12344, -- Siegel des Aufstiegs (Obere Schwarzfelsspitze)
  18249, -- Halbmondschlüssel (Düsterbruch)
  11000, -- Schattenschmiedeschlüssel (Schwarzfelstiefen)
  13704, -- Skelettschlüssel (Scholomance)
  12382, -- Schlüssel zur Stadt (Stratholme)
}
function ns.ScanKeys(db)
  local out = {}
  for _, id in ipairs(KEYS) do
    local n = call(GetItemCount, id, true)
    if C_Item and C_Item.GetItemCount and n == nil then n = call(C_Item.GetItemCount, id, true) end
    out[tostring(id)] = n or 0
  end
  db.keys = out
end

-- ---------------------------------------------------------------- Stufenzeiten, Kills, Quests, Tode je Sitzung
-- Gesamte EP seit Stufe 1 bis (level, xp), soweit die Stufengrenzen bekannt sind
local function xpBetween(db, l0, x0, l1, x1)
  if not (l0 and x0 and l1 and x1) then return 0 end
  if l0 == l1 then return math.max(0, x1 - x0) end
  local m = db.xpMaxByLevel or {}
  local sum = math.max(0, (m[l0] or x0) - x0)
  for l = l0 + 1, l1 - 1 do sum = sum + (m[l] or 0) end
  return sum + x1
end
ns.xpBetween = xpBetween

-- Spielzeit je Stufe: Zeit zwischen zwei Scans der aktuellen Stufe gutschreiben (Lücken über 30 Min. zählen nicht)
local lastTick
function ns.TickLevelTime(db)
  local ch = db.character
  if not ch or not ch.level then return end
  local now = time()
  if lastTick and now - lastTick < 1800 then
    db.levelSecs = db.levelSecs or {}
    db.levelSecs[ch.level] = (db.levelSecs[ch.level] or 0) + (now - lastTick)
  end
  lastTick = now
end

local function curSession()
  local db = ns.db()
  return db.sessions and db.sessions[#db.sessions]
end

local function bump(key, n)
  local s = curSession()
  if s then s[key] = (s[key] or 0) + (n or 1) end
  local r = ns.db().run
  if r then r[key] = (r[key] or 0) + (n or 1) end
end

-- ---------------------------------------------------------------- Dungeon- und Raid-Läufe
-- Stand beim Verlassen merken: ein Lauf endet erst, wenn man 10 Min. draußen bleibt (Geisterlauf nach einem Wipe zählt mit)
local function markLeft(r)
  r.outside = r.outside or time()
  if not r.level1 then r.level1, r.xp1, r.money1 = call(UnitLevel, "player"), call(UnitXP, "player"), call(GetMoney) end
end

local function closeRun(db)
  local r = db.run
  if not r then return end
  db.run = nil
  markLeft(r)
  r.secs = (r.outside or time()) - (r.start or time())
  if r.secs < 60 then return end -- nur kurz drin (z. B. Steine am Eingang)
  r.xp = xpBetween(db, r.level0, r.xp0, r.level1, r.xp1)
  r.gold = (r.money1 or 0) - (r.money0 or 0)
  db.dungeons = db.dungeons or {}
  local d = db.dungeons[r.name] or { runs = 0, secs = 0, kills = 0, xp = 0, deaths = 0, gold = 0, bosses = {} }
  d.runs = d.runs + 1
  d.secs, d.kills, d.xp, d.deaths, d.gold = d.secs + r.secs, d.kills + (r.kills or 0), d.xp + r.xp, d.deaths + (r.deaths or 0), d.gold + r.gold
  for name in pairs(r.bosses or {}) do d.bosses[name] = true end
  d.instanceID, d.raid, d.last = r.instanceID, r.raid, time()
  db.dungeons[r.name] = d
  db.runs = db.runs or {}
  db.runs[#db.runs + 1] = { name = r.name, start = r.start, secs = r.secs, kills = r.kills or 0, xp = r.xp, gold = r.gold, deaths = r.deaths or 0, raid = r.raid }
  while #db.runs > 50 do table.remove(db.runs, 1) end
  ns.markDirty("runs")
end

-- Kills in Instanzen: PARTY_KILL kommt für Tode durch die eigene Gruppe
local cleu = CreateFrame("Frame")
cleu:SetScript("OnEvent", function()
  local _, sub, _, _, _, _, _, dst = CombatLogGetCurrentEventInfo()
  if sub ~= "PARTY_KILL" then return end
  dst = S(dst)
  if dst and dst:find("^Creature") then bump("kills") end
end)

function ns.CheckInstance()
  local db = ns.db()
  local inside, typ = call(IsInInstance)
  local name, _, _, _, maxPlayers, _, _, instanceID = call(GetInstanceInfo)
  local now = time()
  if inside and (typ == "party" or typ == "raid") and name then
    -- andere Instanz, lange draußen oder seit über einer Stunde nichts gehört: neuer Lauf
    local r = db.run
    if r and (r.instanceID ~= instanceID or (r.outside and now - r.outside > 600) or now - (r.seen or now) > 3600) then closeRun(db) end
    if db.run then db.run.outside, db.run.level1, db.run.xp1, db.run.money1 = nil, nil, nil, nil end
    if not db.run then
      local ch = db.character or {}
      db.run = { name = name, instanceID = instanceID, raid = typ == "raid", players = maxPlayers, start = time(),
        level0 = call(UnitLevel, "player") or ch.level, xp0 = call(UnitXP, "player") or ch.xp, money0 = call(GetMoney), bosses = {} }
    end
    db.run.seen = now
    pcall(cleu.RegisterEvent, cleu, "COMBAT_LOG_EVENT_UNFILTERED")
  else
    -- draußen: Lauf abschließen, sobald man länger als 10 Min. raus ist oder woanders hingeht
    if db.run then
      markLeft(db.run)
      if now - db.run.outside > 600 then closeRun(db) end
    end
    pcall(cleu.UnregisterEvent, cleu, "COMBAT_LOG_EVENT_UNFILTERED")
  end
end

-- "Ihr erhaltet %d Erfahrung." (Quest) von "%s stirbt, Ihr erhaltet %d Erfahrung." (Kill) unterscheiden
local questPattern
local function isQuestXP(msg)
  if not msg then return true end
  if questPattern == nil then
    local g = COMBATLOG_XPGAIN_QUEST
    if g then
      g = g:gsub("([%(%)%.%+%-%*%?%[%]%^%$])", "%%%1"):gsub("%%d", "%%d+"):gsub("%%s", ".+")
      questPattern = "^" .. g
    else questPattern = false end
  end
  return questPattern and msg:find(questPattern) ~= nil or false
end

-- Ereignisse für die eigene Erfassung
local ev = CreateFrame("Frame")
for _, e in ipairs({ "PLAYER_DEAD", "QUEST_TURNED_IN", "ENCOUNTER_END", "BOSS_KILL", "CHAT_MSG_COMBAT_XP_GAIN",
  "UPDATE_INSTANCE_INFO", "UPDATE_FACTION", "CURRENCY_DISPLAY_UPDATE", "PLAYER_LOGIN" }) do pcall(ev.RegisterEvent, ev, e) end
local repPending = false
ev:SetScript("OnEvent", function(_, event, a1, a2, _, _, a5)
  local db = ns.db()
  if event == "PLAYER_DEAD" then bump("deaths")
  elseif event == "QUEST_TURNED_IN" then bump("quests")
  elseif event == "CHAT_MSG_COMBAT_XP_GAIN" then
    -- EP-Meldung für einen Kill (nicht für Quests); in Instanzen zählt PARTY_KILL
    if not (db.run and not db.run.outside) and not isQuestXP(S(a1)) then bump("kills") end
  elseif event == "ENCOUNTER_END" then
    if a5 == 1 and db.run and a2 then db.run.bosses[S(a2) or "?"] = true end
  elseif event == "BOSS_KILL" then
    if db.run and a2 then db.run.bosses[S(a2) or "?"] = true end
  elseif event == "UPDATE_INSTANCE_INFO" then ns.run("lockouts", ns.ScanLockouts, db)
  elseif event == "PLAYER_LOGIN" then
    call(RequestRaidInfo)
    C_Timer.After(5, function() ns.run("reputation", ns.ScanReputation, ns.db()) end)
  elseif event == "UPDATE_FACTION" or event == "CURRENCY_DISPLAY_UPDATE" then
    if repPending then return end
    repPending = true
    C_Timer.After(3, function()
      repPending = false
      if InCombatLockdown() then return end
      ns.run("reputation", ns.ScanReputation, ns.db())
      ns.run("currencies", ns.ScanCurrencies, ns.db())
    end)
  end
end)
