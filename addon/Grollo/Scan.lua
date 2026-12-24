-- Grollo: Charakter erfassen (Ausrüstung, Taschen, Bank, Talente, Zauber, Quests, Berufe, Lehrer, Leisten, Position).
-- Alles landet in GrolloDB. WoW schreibt SavedVariables erst beim Neuladen der Oberfläche oder beim Ausloggen.
local _, ns = ...
local S, ST, call, run = ns.S, ns.ST, ns.call, ns.run

local tip = CreateFrame("GameTooltip", "GrolloScanTip", nil, "GameTooltipTemplate")
local tipCache = {}

-- Rot gefärbter Text im Tooltip = "kannst du nicht benutzen" (Waffenart, Rüstungsart, Klasse, Stufe)
local function isRed(fs)
  if not (fs and fs.GetTextColor) then return false end
  local r, g, b = call(fs.GetTextColor, fs)
  r, g, b = S(r), S(g), S(b)
  return type(r) == "number" and type(g) == "number" and type(b) == "number" and r > 0.9 and g < 0.3 and b < 0.3
end

local function readTip(startLine)
  local lines, red = {}, {}
  for n = startLine or 1, tip:NumLines() do
    local l = _G["GrolloScanTipTextLeft" .. n]
    local r = _G["GrolloScanTipTextRight" .. n]
    local t = l and S(l:GetText())
    local rt = r and r:IsShown() and S(r:GetText())
    if type(t) == "string" and t ~= "" then
      if isRed(l) then red[#red + 1] = t end
      if type(rt) == "string" and rt ~= "" then
        if isRed(r) then red[#red + 1] = rt end
        t = t .. "  |  " .. rt
      end
      lines[#lines + 1] = t
    end
  end
  return lines, red
end

local function tipFor(setter, ...)
  tip:SetOwner(WorldFrame, "ANCHOR_NONE")
  tip:ClearLines()
  local ok = pcall(tip[setter], tip, ...)
  local lines, red
  if ok then lines, red = readTip(2) end
  tip:Hide()
  if lines and #lines == 0 then lines, red = nil, nil end
  return lines, red
end

-- Tooltip-Zeilen und die roten davon (leere Liste = WoW hat nichts rot markiert)
local function tooltipLines(link)
  if not link then return nil end
  local c = tipCache[link]
  if c then return c[1], c[2] end
  local lines, red = tipFor("SetHyperlink", link)
  if lines then tipCache[link] = { lines, red } end
  return lines, red
end

local GetInfo = (C_Item and C_Item.GetItemInfo) or GetItemInfo
local GetStats = (C_Item and C_Item.GetItemStats) or GetItemStats
ns.GetItemInfo = GetInfo

-- Werte sprachunabhängig (ITEM_MOD_INTELLECT_SHORT = 7 …); nur Zahlen behalten
local statCache = {}
local function itemStats(link)
  if statCache[link] then return statCache[link] end
  local t = ST(call(GetStats, link))
  if not t then return nil end
  local out, n = {}, 0
  for k, v in pairs(t) do
    k, v = S(k), S(v)
    if type(k) == "string" and type(v) == "number" then out[k] = v; n = n + 1 end
  end
  if n == 0 then return nil end
  statCache[link] = out
  return out
end

local function itemData(link, count)
  link = S(link)
  if type(link) ~= "string" then return nil end
  local name, _, quality, ilvl, minLvl, itype, isub, _, equipLoc, _, sellPrice, classID, subclassID = call(GetInfo, link)
  local lines, red = tooltipLines(link)
  return {
    id = tonumber(link:match("item:(%d+)")), name = name, link = link, count = count or 1,
    quality = quality, ilvl = ilvl, minLevel = minLvl, type = itype, subtype = isub,
    classID = classID, subclassID = subclassID,
    equipLoc = (equipLoc ~= "" and equipLoc) or nil, sellPriceCopper = sellPrice,
    tooltip = lines, stats = itemStats(link),
    red = (equipLoc and equipLoc ~= "" and lines) and red or nil, -- nur für Ausrüstung: was rot ist, kann der Char nicht tragen
  }
end

ns.ItemData = itemData

function ns.numSlots(bag)
  if C_Container and C_Container.GetContainerNumSlots then return call(C_Container.GetContainerNumSlots, bag) or 0 end
  return call(GetContainerNumSlots, bag) or 0
end

function ns.slotItem(bag, slot)
  if C_Container and C_Container.GetContainerItemInfo then
    local info = ST(call(C_Container.GetContainerItemInfo, bag, slot))
    if info then return S(info.hyperlink), S(info.stackCount) end
    return nil
  end
  local _, count, _, _, _, _, link = call(GetContainerItemInfo, bag, slot)
  return link, count
end

local function scanBags(list)
  local out = {}
  for _, bag in ipairs(list) do
    local n = ns.numSlots(bag)
    if n and n > 0 then
      local b = { bag = bag, slots = n, free = 0, items = {} }
      for s = 1, n do
        local link, count = ns.slotItem(bag, s)
        local d = link and itemData(link, count)
        if d then d.slot = s; b.items[#b.items + 1] = d else b.free = b.free + 1 end
      end
      out[#out + 1] = b
    end
  end
  return out
end

-- Platznamen aus den Spieltexten (lokalisiert); die App benennt die Plätze selbst über slotId
local SLOT_KEYS = { "HEADSLOT", "NECKSLOT", "SHOULDERSLOT", "SHIRTSLOT", "CHESTSLOT", "WAISTSLOT", "LEGSSLOT", "FEETSLOT",
  "WRISTSLOT", "HANDSSLOT", "FINGER0SLOT", "FINGER1SLOT", "TRINKET0SLOT", "TRINKET1SLOT", "BACKSLOT",
  "MAINHANDSLOT", "SECONDARYHANDSLOT", "RANGEDSLOT", "TABARDSLOT" }

local function scanEquipment()
  local eq = {}
  for i = 1, 19 do
    local link = call(GetInventoryItemLink, "player", i)
    local d = (link and itemData(link, 1)) or { empty = true }
    d.slotId, d.slotKey = i, SLOT_KEYS[i]
    d.slotName = _G[SLOT_KEYS[i]] or SLOT_KEYS[i]
    local cur, max = call(GetInventoryItemDurability, i)
    if cur and max then d.durability = cur .. "/" .. max end
    eq[#eq + 1] = d
  end
  return eq
end

local function spellName(id)
  if C_Spell and C_Spell.GetSpellName then return call(C_Spell.GetSpellName, id) end
  return (call(GetSpellInfo, id))
end
ns.spellName = spellName
local function spellDesc(id)
  if C_Spell and C_Spell.GetSpellDescription then return call(C_Spell.GetSpellDescription, id) end
  return call(GetSpellDescription, id)
end

-- Talente über das Trait-System (Forever)
local function scanTraitTalents()
  if not (C_ClassTalents and C_ClassTalents.GetActiveConfigID and C_Traits) then return nil end
  local configID = call(C_ClassTalents.GetActiveConfigID)
  if not configID then return { note = "no active talent config" } end
  local config = ST(call(C_Traits.GetConfigInfo, configID))
  local treeIDs = config and ST(config.treeIDs)
  local res = { configID = configID, trees = {} }
  for _, treeID in ipairs(treeIDs or {}) do
    treeID = S(treeID)
    local tree = { treeID = treeID, nodes = {} }
    local cur = ST(call(C_Traits.GetTreeCurrencyInfo, configID, treeID, false))
    if cur then
      tree.currency = {}
      for _, c in ipairs(cur) do
        c = ST(c)
        if c then tree.currency[#tree.currency + 1] = { quantity = S(c.quantity), spent = S(c.spent), maxQuantity = S(c.maxQuantity) } end
      end
    end
    for _, nodeID in ipairs(ST(call(C_Traits.GetTreeNodes, treeID)) or {}) do
      nodeID = S(nodeID)
      local node = ST(call(C_Traits.GetNodeInfo, configID, nodeID))
      if node and type(S(node.posX)) == "number" then
        local n = {
          nodeID = nodeID, posX = S(node.posX), posY = S(node.posY),
          rank = S(node.ranksPurchased) or S(node.currentRank) or 0, activeRank = S(node.activeRank),
          maxRank = S(node.maxRanks), isAvailable = S(node.isAvailable), canPurchase = S(node.canPurchaseRank),
          meetsEdgeRequirements = S(node.meetsEdgeRequirements), entries = {},
        }
        for _, edge in ipairs(ST(node.visibleEdges) or {}) do
          edge = ST(edge)
          if edge and S(edge.targetNode) then n.edgesTo = n.edgesTo or {}; n.edgesTo[#n.edgesTo + 1] = S(edge.targetNode) end
        end
        for _, entryID in ipairs(ST(node.entryIDs) or {}) do
          entryID = S(entryID)
          local entry = ST(call(C_Traits.GetEntryInfo, configID, entryID))
          local def = entry and S(entry.definitionID) and ST(call(C_Traits.GetDefinitionInfo, entry.definitionID))
          local spellID = def and (S(def.spellID) or S(def.overriddenSpellID))
          local e = { entryID = entryID, spellID = spellID, maxRanks = entry and S(entry.maxRanks) }
          if spellID then
            e.name = spellName(spellID)
            e.description = spellDesc(spellID)
          end
          n.entries[#n.entries + 1] = e
        end
        tree.nodes[#tree.nodes + 1] = n
      end
    end
    table.sort(tree.nodes, function(a, b) if a.posX ~= b.posX then return a.posX < b.posX end return (a.posY or 0) < (b.posY or 0) end)
    res.trees[#res.trees + 1] = tree
  end
  return res
end

-- Klassische Talent-API als Rückfall
local function scanClassicTalents()
  local nTabs = call(GetNumTalentTabs) or 0
  if nTabs == 0 then return nil end
  local t = { unspent = call(UnitCharacterPoints, "player"), tabs = {} }
  for tab = 1, nTabs do
    local a, b, c, _, e = call(GetTalentTabInfo, tab)
    local tabName, points
    if type(a) == "number" then tabName, points = b, e else tabName, points = a, c end
    local tt = { name = tabName, pointsSpent = points, talents = {} }
    for i = 1, (call(GetNumTalents, tab) or 0) do
      local name, _, tier, col, rank, maxRank = call(GetTalentInfo, tab, i)
      if name then
        tt.talents[#tt.talents + 1] = { name = name, tier = tier, column = col, rank = rank, maxRank = maxRank,
          tooltip = tipFor("SetTalent", tab, i) }
      end
    end
    t.tabs[#t.tabs + 1] = tt
  end
  return t
end

local function scanTalents()
  local r = { unspentClassic = call(UnitCharacterPoints, "player") }
  r.traits = run("talents_traits", scanTraitTalents)
  r.classic = run("talents_classic", scanClassicTalents)
  return r
end

local function scanSkills()
  local out = {}
  local n = call(GetNumSkillLines) or 0
  for i = 1, n do
    local name, isHeader, _, rank, _, _, max = call(GetSkillLineInfo, i)
    if name and not isHeader then out[#out + 1] = { name = name, rank = rank, max = max } end
  end
  if #out == 0 and GetProfessions then
    for _, idx in ipairs({ call(GetProfessions) }) do
      if idx then
        local name, _, rank, max = call(GetProfessionInfo, idx)
        if name then out[#out + 1] = { name = name, rank = rank, max = max } end
      end
    end
  end
  return out
end

-- Werte mit sprachneutralen Schlüsseln (die App beschriftet sie)
local function scanStats()
  local s = {}
  local keys = { "str", "agi", "sta", "int", "spi" }
  for i = 1, 5 do local _, v = call(UnitStat, "player", i); s[keys[i]] = v end
  local _, armor = call(UnitArmor, "player"); s.armor = armor
  s.health, s.mana = call(UnitHealthMax, "player"), call(UnitPowerMax, "player")
  local base, pos, neg = call(UnitAttackPower, "player")
  if base then s.ap = base + (pos or 0) + (neg or 0) end
  s.crit = call(GetCritChance); s.dodge = call(GetDodgeChance); s.parry = call(GetParryChance)
  s.block = call(GetBlockChance); s.spellCrit = call(GetSpellCritChance, 6)
  s.spellShadow = call(GetSpellBonusDamage, 6); s.spellFire = call(GetSpellBonusDamage, 3)
  s.healing = call(GetSpellBonusHealing)
  return s
end

local function scanQuests()
  local out = {}
  if C_QuestLog and C_QuestLog.GetNumQuestLogEntries then
    local header
    for i = 1, (call(C_QuestLog.GetNumQuestLogEntries) or 0) do
      local info = ST(call(C_QuestLog.GetInfo, i))
      if info and S(info.isHeader) then header = S(info.title) end
      if info and not S(info.isHeader) and S(info.title) then
        local q = { title = S(info.title), level = S(info.level), questID = S(info.questID), zone = header,
          group = S(info.suggestedGroup), failed = S(info.isFailed) }
        if q.questID then
          q.complete = call(C_QuestLog.IsComplete, q.questID)
          local objs = ST(call(C_QuestLog.GetQuestObjectives, q.questID))
          if objs then
            q.objectives = {}
            for _, o in ipairs(objs) do o = ST(o); if o and S(o.text) then q.objectives[#q.objectives + 1] = S(o.text) end end
          end
        end
        out[#out + 1] = q
      end
    end
  elseif GetQuestLogTitle then
    for i = 1, (call(GetNumQuestLogEntries) or 0) do
      local title, level, _, isHeader, _, isComplete = call(GetQuestLogTitle, i)
      if title and not isHeader then out[#out + 1] = { title = title, level = level, complete = (isComplete == 1 or isComplete == true) } end
    end
  end
  return out
end

-- Zauberbuch (Spieler oder Begleiter) inkl. Rang und Tooltip
local function spellTip(id)
  if type(id) ~= "number" then return nil end
  local key = "spell:" .. id
  if tipCache[key] then return tipCache[key] end
  local lines = tipFor("SetSpellByID", id)
  if lines then tipCache[key] = lines end
  return lines
end

local function scanSpellbook(isPet)
  local out = {}
  local SB = C_SpellBook
  if SB and SB.GetSpellBookItemInfo and Enum and Enum.SpellBookSpellBank then
    local bank = isPet and Enum.SpellBookSpellBank.Pet or Enum.SpellBookSpellBank.Player
    local ranges = {}
    if isPet then
      ranges[1] = { name = "Pet", offset = 0, num = (SB.HasPetSpells and call(SB.HasPetSpells)) or 0 }
    else
      for i = 1, (call(SB.GetNumSpellBookSkillLines) or 0) do
        local li = ST(call(SB.GetSpellBookSkillLineInfo, i))
        if li then ranges[#ranges + 1] = { name = S(li.name), offset = S(li.itemIndexOffset) or 0, num = S(li.numSpellBookItems) or 0 } end
      end
    end
    for _, r in ipairs(ranges) do
      for idx = r.offset + 1, r.offset + r.num do
        local info = ST(call(SB.GetSpellBookItemInfo, idx, bank))
        if info and S(info.name) then
          local id = S(info.spellID) or S(info.actionID)
          out[#out + 1] = { tab = r.name, name = S(info.name), rank = S(info.subName), spellID = id,
            passive = S(info.isPassive), itemType = S(info.itemType), tooltip = spellTip(id) }
        end
      end
    end
    if #out > 0 then return out end
  end
  -- klassische API
  local book = isPet and (BOOKTYPE_PET or "pet") or (BOOKTYPE_SPELL or "spell")
  local getName = GetSpellBookItemName or GetSpellName
  local ranges = {}
  if isPet then
    ranges[1] = { name = "Pet", offset = 0, num = (call(HasPetSpells)) or 0 }
  else
    for i = 1, (call(GetNumSpellTabs) or 0) do
      local name, _, offset, num = call(GetSpellTabInfo, i)
      if name then ranges[#ranges + 1] = { name = name, offset = offset or 0, num = num or 0 } end
    end
  end
  for _, r in ipairs(ranges) do
    for idx = r.offset + 1, r.offset + r.num do
      local name, sub = call(getName, idx, book)
      if name then
        local kind, id = call(GetSpellBookItemInfo, idx, book)
        out[#out + 1] = { tab = r.name, name = name, rank = sub, spellID = id, itemType = kind, tooltip = spellTip(id) }
      end
    end
  end
  return out
end

local function scanPet()
  if not call(UnitExists, "pet") then return nil end
  return { name = call(UnitName, "pet"), family = call(UnitCreatureFamily, "pet"), level = call(UnitLevel, "pet"),
    spells = scanSpellbook(true), updated = date("%Y-%m-%d %H:%M:%S") }
end

-- Lehrerfenster: was gibt es, was kostet es (nur solange das Fenster offen ist)
local function scanTrainer()
  local n = call(GetNumTrainerServices) or 0
  if n == 0 then return nil end
  local list = {}
  for i = 1, n do
    local name, b, c, d = call(GetTrainerServiceInfo, i)
    -- Forever liefert (name, icon, status, rang?) statt (name, rang, status)
    local sub, cat = b, c
    if type(b) == "number" then sub, cat = d, c end
    if name and cat ~= "header" then
      list[#list + 1] = { name = name, rank = sub, status = cat, cost = call(GetTrainerServiceCost, i),
        levelReq = call(GetTrainerServiceLevelReq, i) }
    end
  end
  return { trainer = call(UnitName, "npc"), services = list, updated = date("%Y-%m-%d %H:%M:%S") }
end

function ns.SnapshotTrainer()
  local t = scanTrainer()
  if not t then return end
  local db = ns.db()
  db.trainers = db.trainers or {}
  db.trainers[t.trainer or "?"] = t
  ns.markDirty("trainer")
end

-- Aktionsleisten: was liegt auf welchem Platz (Zauber mit Rang, Makros mit Text), plus Tastenbelegung
local BAR_CMD = { { 1, "ACTIONBUTTON" }, { 61, "MULTIACTIONBAR1BUTTON" }, { 49, "MULTIACTIONBAR2BUTTON" },
  { 25, "MULTIACTIONBAR3BUTTON" }, { 37, "MULTIACTIONBAR4BUTTON" }, { 145, "MULTIACTIONBAR5BUTTON" },
  { 157, "MULTIACTIONBAR6BUTTON" }, { 169, "MULTIACTIONBAR7BUTTON" } }
local function bindingFor(slot)
  for _, b in ipairs(BAR_CMD) do
    if slot >= b[1] and slot < b[1] + 12 then return call(GetBindingKey, b[2] .. (slot - b[1] + 1)) end
  end
end
local function spellSub(id)
  if C_Spell and C_Spell.GetSpellSubtext then return call(C_Spell.GetSpellSubtext, id) end
  if GetSpellSubtext then return call(GetSpellSubtext, id) end
end
local function scanActionBars()
  local out = {}
  for slot = 1, 180 do
    local kind, id, sub = call(GetActionInfo, slot)
    if kind then
      local a = { slot = slot, type = kind, id = id, subType = sub, key = bindingFor(slot), text = call(GetActionText, slot) }
      if kind == "spell" and type(id) == "number" then
        a.name, a.rank = spellName(id), spellSub(id)
      elseif kind == "macro" then
        local idx = (type(id) == "number" and id <= 200 and id) or (a.text and call(GetMacroIndexByName, a.text))
        if idx and idx > 0 then
          local mname, _, body = call(GetMacroInfo, idx)
          a.name, a.body, a.macroIndex = mname, body, idx
          local msid = GetMacroSpell and call(GetMacroSpell, idx)
          if type(msid) == "number" then a.macroSpellID, a.macroSpell, a.macroRank = msid, spellName(msid), spellSub(msid) end
        end
      elseif kind == "item" and type(id) == "number" then
        a.name = (call(GetInfo, id))
      end
      out[#out + 1] = a
    end
  end
  return out
end

-- nur überschreiben, wenn die neuen Daten nicht leer sind
local function keep(new, old)
  if new == nil then return old end
  if type(new) == "table" and next(new) == nil and old ~= nil then return old end
  return new
end

-- Aussehen (Frisur, Bart, Hautfarbe …): die API liefert es nur, solange der Barbierstuhl offen ist.
-- Gespeichert werden die IDs aus ChrCustomizationOption/-Choice, genau das, was die App zum Bauen braucht.
local function scanLook()
  if not (C_BarberShop and C_BarberShop.GetAvailableCustomizations) then return nil end
  local cats = ST(call(C_BarberShop.GetAvailableCustomizations))
  if not cats then return nil end
  local choices, n = {}, 0
  local function addOption(o)
    if type(o) ~= "table" or not o.id or type(o.choices) ~= "table" then return end
    local c = o.choices[o.currentChoiceIndex or 1]
    if c and c.id then choices[o.id] = c.id; n = n + 1 end
  end
  for _, cat in ipairs(cats) do
    if type(cat) == "table" and type(cat.options) == "table" then
      for _, o in ipairs(cat.options) do addOption(o) end
    else
      addOption(cat) -- ältere Form: direkt eine Optionsliste
    end
  end
  if n == 0 then return nil end
  return { choices = choices, time = time(), count = n }
end

function ns.SnapshotLook(quiet)
  local look = run("look", scanLook)
  if look then
    ns.db().look = look
    ns.markDirty("look")
    if not quiet then ns.print(ns.L.look:format(look.count)) end
  end
end

function ns.Snapshot(reason)
  local db = ns.db()
  db.character = run("character", function()
    local className, classToken = call(UnitClass, "player")
    local raceName, raceFile, raceId = call(UnitRace, "player")
    return {
      name = call(UnitName, "player"), realm = call(GetRealmName), level = call(UnitLevel, "player"),
      class = className, classToken = classToken, race = raceName, raceFile = raceFile, raceId = raceId,
      sex = call(UnitSex, "player"), faction = call(UnitFactionGroup, "player"),
      xp = call(UnitXP, "player"), xpMax = call(UnitXPMax, "player"), restedXP = call(GetXPExhaustion),
      moneyCopper = call(GetMoney), zone = call(GetRealZoneText), subzone = call(GetSubZoneText),
    }
  end) or db.character
  db.equipment = keep(run("equipment", scanEquipment), db.equipment)
  db.bags = keep(run("bags", scanBags, { 0, 1, 2, 3, 4, 5, -2 }), db.bags)
  db.talents = keep(run("talents", scanTalents), db.talents)
  db.skills = keep(run("skills", scanSkills), db.skills)
  db.stats = keep(run("stats", scanStats), db.stats)
  db.quests = keep(run("quests", scanQuests), db.quests)
  db.spells = keep(run("spells", scanSpellbook, false), db.spells)
  db.actionbars = keep(run("actionbars", scanActionBars), db.actionbars)
  local pet = run("pet", scanPet)
  if pet and pet.family then
    db.pets = db.pets or {}
    db.pets[pet.family] = pet
    db.activePet = pet.family
  end
  db.errors = next(ns.errors) and ns.errors or nil
  db.version = 7
  db.addon = { name = "Grollo", version = ns.VERSION, locale = GetLocale() }
  db.updated = date("%Y-%m-%d %H:%M:%S")
  db.updatedReason = reason
end

function ns.SnapshotBank()
  local db = ns.db()
  local bags = { -1 }
  for i = 6, 12 do bags[#bags + 1] = i end
  db.bank = keep(run("bank", scanBags, bags), db.bank)
  db.bankUpdated = date("%Y-%m-%d %H:%M:%S")
  ns.markDirty("bank")
end

-- Rezepte: nur auslesbar, solange ein Berufsfenster offen ist
local function scanRecipesModern()
  local T = C_TradeSkillUI
  if not (T and T.GetAllRecipeIDs and T.GetRecipeInfo) then return nil end
  local function nonempty(...)
    for i = 1, select("#", ...) do
      local v = S((select(i, ...)))
      if type(v) == "string" and v ~= "" then return v end
    end
  end
  local child = ST(call(T.GetChildProfessionInfo)) or {}
  local base = ST(call(T.GetBaseProfessionInfo)) or {}
  local profName = nonempty(base.professionName, child.parentProfessionName, child.professionName,
    (call(T.GetTradeSkillDisplayName, S(base.professionID))), (call(GetTradeSkillLine)))
  local prof = {}
  for _, src in ipairs({ child, base }) do
    if (S(src.maxSkillLevel) or 0) > 0 then prof = src; break end
  end
  local ids = ST(call(T.GetAllRecipeIDs))
  if not profName or not ids or #ids == 0 then return nil end
  local list = {}
  for _, rid in ipairs(ids) do
    rid = S(rid)
    local info = ST(call(T.GetRecipeInfo, rid))
    if info and not S(info.isDummyRecipe) then
      local r = { recipeID = rid, name = S(info.name), learned = S(info.learned), craftable = S(info.craftable),
        numAvailable = S(info.numAvailable), difficulty = S(info.relativeDifficulty), category = S(info.categoryID) }
      local sch = T.GetRecipeSchematic and ST(call(T.GetRecipeSchematic, rid, false))
      if sch then
        r.output = S(sch.outputItemID); r.reagents = {}
        for _, slot in ipairs(ST(sch.reagentSlotSchematics) or {}) do
          slot = ST(slot)
          local rg = slot and ST(slot.reagents) and ST(slot.reagents[1])
          local itemID = rg and S(rg.itemID)
          if itemID then
            local rname = (call(GetInfo, itemID)) or (C_Item and C_Item.GetItemNameByID and call(C_Item.GetItemNameByID, itemID))
            if not rname and C_Item and C_Item.RequestLoadItemDataByID then pcall(C_Item.RequestLoadItemDataByID, itemID) end
            r.reagents[#r.reagents + 1] = { itemID = itemID, name = rname, qty = S(slot.quantityRequired) }
          end
        end
      end
      list[#list + 1] = r
    end
  end
  return profName, { rank = S(prof.skillLevel), max = S(prof.maxSkillLevel), recipes = list }
end

local function scanRecipesClassic()
  local n = call(GetNumTradeSkills) or 0
  local profName = call(GetTradeSkillLine)
  if n == 0 or not profName then return nil end
  local list = {}
  for i = 1, n do
    local name, kind, avail = call(GetTradeSkillInfo, i)
    if name and kind ~= "header" then
      local r = { name = name, difficulty = kind, numAvailable = avail, learned = true, reagents = {} }
      for j = 1, (call(GetTradeSkillNumReagents, i) or 0) do
        local rn, _, rc = call(GetTradeSkillReagentInfo, i, j)
        r.reagents[#r.reagents + 1] = { name = rn, qty = rc }
      end
      list[#list + 1] = r
    end
  end
  return profName, { recipes = list }
end

local function snapshotRecipes()
  local name, data = scanRecipesModern()
  if not name then name, data = scanRecipesClassic() end
  if not name then return end
  local db = ns.db()
  db.recipes = db.recipes or {}
  data.updated = date("%Y-%m-%d %H:%M:%S")
  db.recipes[""] = nil
  db.recipes[name] = data
  ns.markDirty("recipes")
  -- Zutatennamen nachladen, falls Items noch nicht im Cache waren
  C_Timer.After(3, function()
    for _, r in ipairs(data.recipes) do
      for _, rg in ipairs(r.reagents or {}) do
        if not rg.name and rg.itemID then rg.name = (call(GetInfo, rg.itemID)) end
      end
    end
  end)
end

local recipePending = false
function ns.ScheduleRecipes()
  if recipePending then return end
  recipePending = true
  C_Timer.After(1, function() recipePending = false; run("recipes", snapshotRecipes) end)
end

-- Karte: Position + Questpunkte der aktuellen Zone (sammelt sich beim Reisen)
function ns.ScanPosition(db)
  if not (C_Map and C_Map.GetBestMapForUnit) then return end
  local map = call(C_Map.GetBestMapForUnit, "player")
  if not map then return end
  local pos = call(C_Map.GetPlayerMapPosition, map, "player")
  local x, y
  if type(pos) == "table" and pos.GetXY then x, y = call(pos.GetXY, pos) end
  local info = ST(call(C_Map.GetMapInfo, map))
  db.position = { map = map, name = info and S(info.name), x = x, y = y, artID = call(C_Map.GetMapArtID, map), time = time() }
  if C_QuestLog and C_QuestLog.GetQuestsOnMap then
    local list = ST(call(C_QuestLog.GetQuestsOnMap, map))
    if list then
      local out = {}
      for _, q in ipairs(list) do
        q = ST(q)
        if q and S(q.questID) and S(q.x) then out[#out + 1] = { questID = S(q.questID), x = S(q.x), y = S(q.y) } end
      end
      db.questPOI = db.questPOI or {}
      db.questPOI[map] = { name = db.position.name, artID = db.position.artID, quests = out, time = time() }
    end
  end
end

-- Sitzungen: Start beim Einloggen, Ende bei jedem Scan nachziehen
function ns.TrackSession(db, isLogin)
  local ch = db.character
  if not ch or not ch.level then return end
  db.xpMaxByLevel = db.xpMaxByLevel or {}
  if ch.xpMax then db.xpMaxByLevel[ch.level] = ch.xpMax end
  db.sessions = db.sessions or {}
  local cur = db.sessions[#db.sessions]
  local now = time()
  if isLogin or not cur or now - (cur.stop or 0) > 1800 then
    cur = { start = now, level0 = ch.level, xp0 = ch.xp, money0 = ch.moneyCopper }
    db.sessions[#db.sessions + 1] = cur
    while #db.sessions > 100 do table.remove(db.sessions, 1) end
  end
  cur.stop, cur.level, cur.xp, cur.money = now, ch.level, ch.xp, ch.moneyCopper
end
