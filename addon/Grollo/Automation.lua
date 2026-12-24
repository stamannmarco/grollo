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
-- Neues Teil in der Tasche besser als das Angelegte? Bewertet mit denselben Gewichten wie die App
-- (Weights.lua, je Klasse und Talentbaum mit den meisten Punkten), nicht nach Gegenstandsstufe.
local LOC_SLOTS = { INVTYPE_HEAD = { 1 }, INVTYPE_NECK = { 2 }, INVTYPE_SHOULDER = { 3 }, INVTYPE_CHEST = { 5 }, INVTYPE_ROBE = { 5 },
  INVTYPE_WAIST = { 6 }, INVTYPE_LEGS = { 7 }, INVTYPE_FEET = { 8 }, INVTYPE_WRIST = { 9 }, INVTYPE_HAND = { 10 },
  INVTYPE_FINGER = { 11, 12 }, INVTYPE_TRINKET = { 13, 14 }, INVTYPE_CLOAK = { 15 },
  INVTYPE_WEAPON = { 16 }, INVTYPE_WEAPONMAINHAND = { 16 }, INVTYPE_SHIELD = { 17 }, INVTYPE_HOLDABLE = { 17 }, INVTYPE_WEAPONOFFHAND = { 17 },
  INVTYPE_RANGED = { 18 }, INVTYPE_RANGEDRIGHT = { 18 }, INVTYPE_THROWN = { 18 }, INVTYPE_RELIC = { 18 } }

-- Schnittstellen-Werte -> Schlüssel der Gewichte (wie in der App)
local API = { ITEM_MOD_STRENGTH_SHORT = "str", ITEM_MOD_AGILITY_SHORT = "agi", ITEM_MOD_STAMINA_SHORT = "sta",
  ITEM_MOD_INTELLECT_SHORT = "int", ITEM_MOD_SPIRIT_SHORT = "spi", RESISTANCE0_NAME = "armor",
  ITEM_MOD_ATTACK_POWER_SHORT = "ap", ITEM_MOD_RANGED_ATTACK_POWER_SHORT = "rap", ITEM_MOD_FERAL_ATTACK_POWER_SHORT = "feral_ap",
  ITEM_MOD_SPELL_DAMAGE_DONE_SHORT = "sp", ITEM_MOD_SPELL_HEALING_DONE_SHORT = "heal",
  ITEM_MOD_SHADOW_DAMAGE_DONE_SHORT = "sp_shadow", ITEM_MOD_FIRE_DAMAGE_DONE_SHORT = "sp_fire", ITEM_MOD_FROST_DAMAGE_DONE_SHORT = "sp_frost",
  ITEM_MOD_ARCANE_DAMAGE_DONE_SHORT = "sp_arcane", ITEM_MOD_NATURE_DAMAGE_DONE_SHORT = "sp_nature", ITEM_MOD_HOLY_DAMAGE_DONE_SHORT = "sp_holy",
  ITEM_MOD_MANA_REGENERATION_SHORT = "mp5", ITEM_MOD_HEALTH_REGENERATION_SHORT = "hp5",
  ITEM_MOD_CRIT_RATING_SHORT = "crit", ITEM_MOD_CRIT_MELEE_RATING_SHORT = "crit", ITEM_MOD_CRIT_RANGED_RATING_SHORT = "crit", ITEM_MOD_CRIT_SPELL_RATING_SHORT = "spell_crit",
  ITEM_MOD_HIT_RATING_SHORT = "hit", ITEM_MOD_HIT_MELEE_RATING_SHORT = "hit", ITEM_MOD_HIT_RANGED_RATING_SHORT = "hit", ITEM_MOD_HIT_SPELL_RATING_SHORT = "spell_hit",
  ITEM_MOD_DEFENSE_SKILL_RATING_SHORT = "defense", ITEM_MOD_DODGE_RATING_SHORT = "dodge", ITEM_MOD_PARRY_RATING_SHORT = "parry",
  ITEM_MOD_BLOCK_RATING_SHORT = "block", ITEM_MOD_BLOCK_VALUE_SHORT = "block_value", ITEM_MOD_SPELL_PENETRATION_SHORT = "spell_pen" }

local function dpsKey(it)
  if it.classID == 2 and it.subclassID == 19 then return "wand_dps" end
  if it.classID == 2 and (it.subclassID == 2 or it.subclassID == 3 or it.subclassID == 16 or it.subclassID == 18) then return "ranged_dps" end
  return "weapon_dps"
end

local function itemScore(it, w)
  local sum = 0
  for k, v in pairs(it.stats or {}) do
    if k == "ITEM_MOD_SPELL_POWER_SHORT" then sum = sum + v * ((w.sp or 0) + (w.heal or 0))
    elseif k == "ITEM_MOD_DAMAGE_PER_SECOND_SHORT" then sum = sum + v * (w[dpsKey(it)] or 0)
    elseif API[k] then sum = sum + v * (w[API[k]] or 0) end
  end
  return sum
end

-- Talentbaum mit den meisten Punkten (Bäume nach X-Position wie im Spiel)
local function treePoints(db)
  local nodes = {}
  for _, t in ipairs(db.talents and db.talents.traits and db.talents.traits.trees or {}) do
    for _, n in ipairs(t.nodes or {}) do nodes[#nodes + 1] = n end
  end
  local xs, seen = {}, {}
  for _, n in ipairs(nodes) do if n.posX and not seen[n.posX] then seen[n.posX] = true; xs[#xs + 1] = n.posX end end
  table.sort(xs)
  local bases = {}
  for i, x in ipairs(xs) do if i == 1 or x - xs[i - 1] > 1200 then bases[#bases + 1] = x end end
  local pts = { 0, 0, 0 }
  for _, n in ipairs(nodes) do
    local tree
    for i, b in ipairs(bases) do if (n.posX or 0) >= b then tree = i end end
    if tree and tree <= 3 then pts[tree] = pts[tree] + (n.activeRank or 0) end
  end
  return pts
end

function ns.WeightsFor(db)
  local specs = ns.WEIGHTS and ns.WEIGHTS[(db.character or {}).classToken or ""]
  if not specs then return nil end
  local pts, best = treePoints(db), nil
  for i = 1, 3 do if pts[i] > 0 and (not best or pts[i] > pts[best]) then best = i end end
  for _, sp in ipairs(specs) do if best and sp.tree == best then return sp.w end end
  for _, sp in ipairs(specs) do if sp.default then return sp.w end end
  return specs[1] and specs[1].w
end

-- Kann der Char das tragen? WoW markiert es im Tooltip rot (außer der Stufe, die prüfen wir selbst)
local function wearable(it)
  for _, line in ipairs(it.red or {}) do
    if not (line:find("^Benötigt Stufe") or line:find("^Requires Level")) then return false end
  end
  return true
end

ns.LOC_SLOTS, ns.ItemScore, ns.Wearable = LOC_SLOTS, itemScore, wearable

local seenLinks
function ns.CheckUpgrades(db)
  local first = seenLinks == nil
  seenLinks = seenLinks or {}
  local ch = db.character or {}
  local w = ns.WeightsFor(db)
  local eqScore = {}
  for _, e in ipairs(db.equipment or {}) do
    if e.slotId then eqScore[e.slotId] = (not e.empty and w and itemScore(e, w)) or 0 end
  end
  for _, b in ipairs(db.bags or {}) do
    for _, it in ipairs(b.items or {}) do
      if it.link and not seenLinks[it.link] then
        seenLinks[it.link] = true
        local slots = it.equipLoc and LOC_SLOTS[it.equipLoc]
        if not first and w and ns.opt().notify and slots and (it.minLevel or 0) <= (ch.level or 0) and it.red and wearable(it) then
          local new, worst = itemScore(it, w), nil
          for _, sl in ipairs(slots) do local v = eqScore[sl] or 0; if not worst or v < worst then worst = v end end
          if new > 0 and worst and new > worst * 1.02 + 0.5 then ns.notice(L.upgrade:format(it.link), false) end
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
