-- Grollo: Händler (Plunder, Reparatur), Meldungen (Stufe, Upgrade), Quest-Automatik.
-- Alles abschaltbar; die Quest-Automatik ist standardmäßig aus und pausiert bei gedrückter Umschalttaste.
local _, ns = ...
local L, call = ns.L, ns.call

-- ---------------------------------------------------------------- Händler
-- Verkaufen über UseContainerItem ist nur erlaubt, solange das Händlerfenster offen ist; sonst wäre es "Benutzen",
-- und das darf nur die Blizzard-Oberfläche (Meldung "Grollo wurde geblockt"). Bei MERCHANT_SHOW ist das Fenster
-- noch nicht offen. Deshalb erst kurz danach und in Runden, und jede Runde nur mit offenem Fenster (wie Leatrix Plus).

-- Macht Leatrix Plus das auch? Dann einmal je Sitzung darauf hinweisen (sonst wird doppelt verkauft und repariert).
local function leatrix(key)
  local loaded = C_AddOns and C_AddOns.IsAddOnLoaded and call(C_AddOns.IsAddOnLoaded, "Leatrix_Plus")
  return loaded and type(LeaPlusDB) == "table" and LeaPlusDB[key] == "On" or false
end
local hinted = false
local function leatrixHint(o)
  if hinted then return end
  local what = {}
  if o.sell and leatrix("AutoSellJunk") then what[#what + 1] = L.lpSell end
  if o.repair and leatrix("AutoRepairGear") then what[#what + 1] = L.lpRepair end
  if #what > 0 then hinted = true; ns.print(L.leatrixBoth:format(table.concat(what, " / "))) end
end

local function merchantOpen()
  return MerchantFrame ~= nil and MerchantFrame:IsShown() and not InCombatLockdown()
end

-- graue Gegenstände mit Verkaufswert: { Tasche, Platz, Wert }
local function junk()
  local list = {}
  for bag = 0, 5 do
    for s = 1, ns.numSlots(bag) do
      local link, count = ns.slotItem(bag, s)
      if link then
        local _, _, q, _, _, _, _, _, _, _, price = call(ns.GetItemInfo, link)
        if q == 0 and price and price > 0 then list[#list + 1] = { bag, s, price * (count or 1) } end
      end
    end
  end
  return list
end

local sellRun = 0
function ns.StopSelling() sellRun = sellRun + 1 end

local function sell()
  ns.StopSelling()
  local run, rounds = sellRun, 0
  local first = junk()
  if #first == 0 then return end
  local total = 0
  for _, j in ipairs(first) do total = total + j[3] end
  local use = (C_Container and C_Container.UseContainerItem) or UseContainerItem
  local function step()
    if run ~= sellRun then return end
    if not merchantOpen() then ns.StopSelling(); return end
    rounds = rounds + 1
    local left = junk()
    if #left == 0 or rounds > 10 then
      ns.StopSelling()
      local rest = 0
      for _, j in ipairs(left) do rest = rest + j[3] end
      local n = #first - #left
      if n > 0 then ns.print(L.sold:format(n, ns.money(total - rest))) end
      return
    end
    for _, j in ipairs(left) do
      if not merchantOpen() then break end
      pcall(use, j[1], j[2])
    end
    C_Timer.After(0.2, function() ns.run("sell", step) end)
  end
  C_Timer.After(0.2, function() ns.run("sell", step) end)
end

function ns.OnMerchant()
  local o = ns.opt()
  if IsShiftKeyDown() then return end -- Umschalt: diesmal nichts automatisch
  leatrixHint(o)
  if o.sell then sell() end
  if o.repair and call(CanMerchantRepair) then
    local cost, need = call(GetRepairAllCost)
    if cost and cost > 0 and need then
      local guild = o.guildRepair and call(CanGuildBankRepair) and (call(GetGuildBankWithdrawMoney) or 0) >= cost
      if guild then
        pcall(RepairAllItems, true)
        ns.print(L.repaired:format(ns.money(cost)) .. L.repairGuild)
      elseif cost <= (call(GetMoney) or 0) then
        pcall(RepairAllItems)
        ns.print(L.repaired:format(ns.money(cost)))
      else
        ns.print(L.noMoney:format(ns.money(cost)))
      end
    end
  end
end

-- ---------------------------------------------------------------- Stufenaufstieg
-- Was gibt es beim Lehrer neu (aus den gespeicherten Lehrerlisten)?
function ns.OnLevelUp(lvl)
  if not ns.opt().notify or type(lvl) ~= "number" then return end
  local seen, names = {}, {}
  for _, t in pairs(ns.db().trainers or {}) do
    for _, sv in ipairs(t.services or {}) do
      if sv.levelReq == lvl and sv.name and not seen[sv.name] then seen[sv.name] = true; names[#names + 1] = sv.name end
    end
  end
  if #names > 0 then
    if #names > 6 then names = { unpack(names, 1, 6) }; names[7] = "…" end
    ns.notice(L.levelUp:format(lvl, table.concat(names, ", ")), true)
  else
    ns.notice(L.levelUpNoData:format(lvl), true)
  end
end

-- ---------------------------------------------------------------- Upgrade-Hinweis
-- Neues Rüstungsteil in der Tasche mit deutlich höherer Gegenstandsstufe als das Angelegte?
local LOC_SLOTS = { INVTYPE_HEAD = { 1 }, INVTYPE_NECK = { 2 }, INVTYPE_SHOULDER = { 3 }, INVTYPE_CHEST = { 5 }, INVTYPE_ROBE = { 5 },
  INVTYPE_WAIST = { 6 }, INVTYPE_LEGS = { 7 }, INVTYPE_FEET = { 8 }, INVTYPE_WRIST = { 9 }, INVTYPE_HAND = { 10 },
  INVTYPE_FINGER = { 11, 12 }, INVTYPE_TRINKET = { 13, 14 }, INVTYPE_CLOAK = { 15 }, INVTYPE_SHIELD = { 17 }, INVTYPE_HOLDABLE = { 17 } }
-- Rüstungsklassen: 1 Stoff, 2 Leder, 3 Kette, 4 Platte, 6 Schild
local WEAR = { [2] = { MAGE = false, PRIEST = false, WARLOCK = false },
  [3] = { HUNTER = true, SHAMAN = true, WARRIOR = true, PALADIN = true },
  [4] = { WARRIOR = true, PALADIN = true }, [6] = { WARRIOR = true, PALADIN = true, SHAMAN = true } }
local function canWear(class, it)
  if it.classID ~= 4 then return false end
  local sub = it.subclassID
  if sub == 2 then return WEAR[2][class] ~= false end
  if WEAR[sub] then return WEAR[sub][class] == true end
  return sub == 0 or sub == 1
end
local seenLinks
function ns.CheckUpgrades(db)
  local first = seenLinks == nil
  seenLinks = seenLinks or {}
  local ch = db.character or {}
  local eqIlvl = {}
  for _, e in ipairs(db.equipment or {}) do if e.slotId then eqIlvl[e.slotId] = (not e.empty and e.ilvl) or 0 end end
  for _, b in ipairs(db.bags or {}) do
    for _, it in ipairs(b.items or {}) do
      if it.link and not seenLinks[it.link] then
        seenLinks[it.link] = true
        local slots = it.equipLoc and LOC_SLOTS[it.equipLoc]
        if not first and ns.opt().notify and slots and (it.minLevel or 0) <= (ch.level or 0) and canWear(ch.classToken, it) and it.ilvl then
          local worst
          for _, sl in ipairs(slots) do local v = eqIlvl[sl] or 0; if not worst or v < worst then worst = v end end
          if worst and it.ilvl >= worst + 3 then ns.notice(L.upgrade:format(it.link, it.ilvl, worst), false) end
        end
      end
    end
  end
end

-- ---------------------------------------------------------------- Quest-Automatik
-- Vorbild: die Automatik-Schalter von Leatrix Plus und OneForAll. Bewusst vorsichtig:
-- keine Belohnungswahl, keine Quests, die Gold kosten, Umschalttaste pausiert.
local function paused() return IsShiftKeyDown() end

local function gossipQuests()
  local o = ns.opt()
  if not C_GossipInfo then return false end
  if o.questTurnIn and C_GossipInfo.GetActiveQuests then
    for _, q in ipairs(call(C_GossipInfo.GetActiveQuests) or {}) do
      if q.isComplete and q.questID then pcall(C_GossipInfo.SelectActiveQuest, q.questID); return true end
    end
  end
  if o.questAccept and C_GossipInfo.GetAvailableQuests then
    for _, q in ipairs(call(C_GossipInfo.GetAvailableQuests) or {}) do
      if q.questID then pcall(C_GossipInfo.SelectAvailableQuest, q.questID); return true end
    end
  end
  return false
end

local function greetingQuests()
  local o = ns.opt()
  if o.questTurnIn then
    for i = 1, (call(GetNumActiveQuests) or 0) do
      local _, complete = call(GetActiveTitle, i)
      if complete then pcall(SelectActiveQuest, i); return end
    end
  end
  if o.questAccept then
    if (call(GetNumAvailableQuests) or 0) > 0 then pcall(SelectAvailableQuest, 1) end
  end
end

function ns.OnQuestEvent(event)
  local o = ns.opt()
  if not (o.questAccept or o.questTurnIn) or paused() then return end
  if event == "QUEST_DETAIL" and o.questAccept then
    if QuestGetAutoAccept and call(QuestGetAutoAccept) then
      -- vom Spiel schon angenommen, nur Fenster schließen
      if CloseQuest then pcall(CloseQuest) end
    else
      pcall(AcceptQuest)
    end
  elseif event == "QUEST_PROGRESS" and o.questTurnIn then
    if call(IsQuestCompletable) and (call(GetQuestMoneyToGet) or 0) == 0 then pcall(CompleteQuest) end
  elseif event == "QUEST_COMPLETE" and o.questTurnIn then
    local n = call(GetNumQuestChoices) or 0
    if n <= 1 and (call(GetQuestMoneyToGet) or 0) == 0 then pcall(GetQuestReward, n) end
  elseif event == "GOSSIP_SHOW" then
    gossipQuests()
  elseif event == "QUEST_GREETING" then
    greetingQuests()
  end
end
