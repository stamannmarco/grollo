-- Minimaler WoW-API-Mock für Rauchtests des Grollo-Addons (Lua 5.1)
local calls = {}
local function stubObj(name)
  local o = { __name = name, scripts = {}, shown = true, points = {} }
  return setmetatable(o, { __index = function(t, k)
    if type(k) ~= "string" or not k:match("^%u") then return nil end
    if k == "SetScript" then return function(self, ev, fn) self.scripts[ev] = fn end end
    if k == "GetScript" then return function(self, ev) return self.scripts[ev] end end
    if k == "HookScript" then return function(self, ev, fn) self.scripts[ev] = fn end end
    if k == "Show" then return function(self) self.shown = true; if self.scripts.OnShow then self.scripts.OnShow(self) end end end
    if k == "Hide" then return function(self) self.shown = false end end
    if k == "IsShown" then return function(self) return self.shown end end
    if k == "SetShown" then return function(self, v) self.shown = v end end
    if k == "GetChecked" then return function(self) return self.checked end end
    if k == "SetChecked" then return function(self, v) self.checked = v end end
    if k == "CreateTexture" or k == "CreateFontString" then return function(self) return stubObj(k) end end
    if k == "GetStringWidth" then return function() return 100 end end
    if k == "GetWidth" or k == "GetHeight" then return function() return 140 end end
    if k == "GetCenter" then return function() return 500, 500 end end
    if k == "GetEffectiveScale" then return function() return 1 end end
    if k == "NumLines" then return function() return 3 end end
    if k == "GetPoint" then return function() return "CENTER", nil, "CENTER", 10, 20 end end
    -- Kampflog ist für Addons gesperrt (WoW meldet "Addon wurde geblockt")
    if k == "RegisterEvent" or k == "UnregisterEvent" then return function(self, e)
      if e:find("^COMBAT_LOG_EVENT") then FORBIDDEN_EVENTS = (FORBIDDEN_EVENTS or 0) + 1; return end
      local ev = rawget(self, "events") or {}; rawset(self, "events", ev); ev[e] = (k == "RegisterEvent") or nil end end
    return function(...) calls[#calls+1] = name .. ":" .. k; return nil end
  end })
end
_G.stubObj = stubObj
frames = {}
function CreateFrame(kind, name, parent, template)
  local f = stubObj(kind .. ":" .. tostring(name))
  if name then _G[name] = f end
  frames[#frames+1] = f
  return f
end
-- Tooltip-Zeilen: MOCK_TIP = { [2] = { "Text", rot? }, … } (sonst leer)
for i = 1, 5 do
  local l, r = stubObj("l"), stubObj("r")
  rawset(l, "GetText", function() return MOCK_TIP and MOCK_TIP[i] and MOCK_TIP[i][1] end)
  rawset(l, "GetTextColor", function() if MOCK_TIP and MOCK_TIP[i] and MOCK_TIP[i][2] then return 1, 0.125, 0.125 end return 1, 1, 1 end)
  rawset(r, "IsShown", function() return false end)
  _G["GrolloScanTipTextLeft" .. i], _G["GrolloScanTipTextRight" .. i] = l, r
end
UIParent, WorldFrame, Minimap, GameTooltip = stubObj("UIParent"), stubObj("WorldFrame"), stubObj("Minimap"), stubObj("GameTooltip")
UISpecialFrames = {}
BackdropTemplateMixin = {}
tinsert = table.insert
strtrim = function(s) return (s:gsub("^%s+", ""):gsub("%s+$", "")) end
date = os.date; time = os.time
debugstack = function() return "" end
GetLocale = function() return LOCALE or "deDE" end
C_AddOns = { GetAddOnMetadata = function() return "2.0.0" end, IsAddOnLoaded = function(n) return n == "Leatrix_Plus" and LEATRIX ~= nil end }
SOLDSLOTS = {}
GetCoinTextureString = function(c) return c .. "c" end
InCombatLockdown = function() return false end
IsShiftKeyDown = function() return SHIFT or false end
IsControlKeyDown = function() return CTRL or false end
GetCursorPosition = function() return 600, 600 end
GetMinimapShape = function() return "ROUND" end
PlaySound = function() end
reloaded = 0
ReloadUI = function() reloaded = reloaded + 1 end
timers = {}
C_Timer = { After = function(t, fn) timers[#timers+1] = fn end }
function runTimers() local n = 0; while #timers > 0 and n < 50 do local fn = table.remove(timers, 1); fn(); n = n + 1 end end
UnitName = function(u) return u == "player" and "Testo" or "Wichtel" end
UnitClass = function() return "Hexenmeister", "WARLOCK" end
UnitRace = function() return "Orc", "Orc", 2 end
UnitLevel = function() return LEVEL or 36 end
UnitSex = function() return 2 end
UnitFactionGroup = function() return "Horde" end
UnitXP = function() return 1000 end
UnitXPMax = function() return 70000 end
UnitExists = function() return true end
UnitCreatureFamily = function() return "Leerwandler" end
UnitStat = function(_, i) return i * 10, i * 12 end
UnitArmor = function() return 300, 320 end
UnitHealthMax = function() return 1500 end
UnitPowerMax = function() return 2000 end
UnitAttackPower = function() return 100, 5, 0 end
UnitCharacterPoints = function() return 0 end
GetXPExhaustion = function() return 0 end
GetMoney = function() return MONEY or 123456 end
GetRealZoneText = function() return "Desolace" end
GetSubZoneText = function() return "Magram" end
GetRealmName = function() return "Trollo" end
GetCritChance = function() return 5.5 end
GetDodgeChance = function() return 4 end
GetParryChance = function() return 0 end
GetBlockChance = function() return 0 end
GetSpellCritChance = function() return 6.1 end
GetSpellBonusDamage = function() return 42 end
GetSpellBonusHealing = function() return 10 end
C_Item = {
  GetItemInfo = function(link) return "Testgegenstand", link, (link:find("1003") and 0 or 2), 30, 25, "Rüstung", "Stoff", 1, "INVTYPE_HEAD", 0, 500, 4, 1 end,
  GetItemStats = function(link) return { ITEM_MOD_INTELLECT_SHORT = link:find("3001") and 20 or link:find("3002") and 3 or 7 } end,
}
-- Auktionshaus: 4 Angebote (Index ab 0). 3001 Kopf-Upgrade in zwei Preisen, 3002 Kopf schlechter, 11176 Traumstaub (5 Stück)
C_Item.GetItemInfoInstant = function(id) if id == 11176 then return id, "", "", "", 1, 7, 12 end return id, "Rüstung", "Stoff", "INVTYPE_HEAD", 1, 4, 1 end
C_Item.RequestLoadItemDataByID = function(id) LOADED = (LOADED or 0) + 1 end
AUCTIONS = { { 1, 90000, 3001 }, { 1, 50000, 3001 }, { 1, 100, 3002 }, { 5, 1000, 11176 } }
C_AuctionHouse = {
  ReplicateItems = function() REPLICATED = (REPLICATED or 0) + 1 end,
  GetNumReplicateItems = function() return #AUCTIONS end,
  GetReplicateItemInfo = function(i) local a = AUCTIONS[i + 1]; return "x", 1, a[1], 2, true, 30, "", 1, 1, a[2], 0, nil, nil, nil, nil, 0, a[3], true end,
  GetReplicateItemLink = function(i) if (LOADED or 0) == 0 then return nil end return "|Hitem:" .. AUCTIONS[i + 1][3] .. "|h" end,
}
C_Container = {
  GetContainerNumSlots = function(bag) return bag == 0 and 16 or 0 end,
  GetContainerItemInfo = function(bag, slot) if slot <= 3 and not SOLDSLOTS[slot] then return { hyperlink = "|Hitem:" .. (1000 + slot) .. "|h", stackCount = 1 } end end,
  -- Verkaufen nur mit offenem Händlerfenster, sonst wäre es ein geschützter Aufruf
  UseContainerItem = function(bag, slot)
    if not (MerchantFrame and MerchantFrame:IsShown()) then FORBIDDEN = (FORBIDDEN or 0) + 1; return end
    SOLDSLOTS[slot] = true; SOLD = (SOLD or 0) + 1
  end,
}
GetInventoryItemLink = function(_, i) if i ~= 4 then return "|Hitem:" .. (2000 + i) .. "|h" end end
GetInventoryItemDurability = function(i) return 20, 50 end
C_Spell = { GetSpellName = function(id) return "Zauber" .. id end, GetSpellDescription = function() return "Beschreibung" end, GetSpellSubtext = function() return "Rang 3" end }
IsPlayerSpell = function() return false end
IsSpellKnown = function() return false end
C_SpellBook = { GetNumSpellBookSkillLines = function() return 1 end,
  GetSpellBookSkillLineInfo = function() return { name = "Gebrechen", itemIndexOffset = 0, numSpellBookItems = 2 } end,
  GetSpellBookItemInfo = function(idx) return { name = "Verderbnis", spellID = 172 + idx, subName = "Rang 2" } end,
  HasPetSpells = function() return 1 end }
Enum = { SpellBookSpellBank = { Player = 0, Pet = 1 } }
C_ClassTalents = { GetActiveConfigID = function() return 7 end }
C_Traits = { GetConfigInfo = function() return { treeIDs = { 1 } } end, GetTreeCurrencyInfo = function() return { { quantity = 1, spent = 20 } } end,
  GetTreeNodes = function() return { 11, 12 } end,
  GetNodeInfo = function(_, id) return { posX = id * 600, posY = 600, activeRank = 1, maxRanks = 3, entryIDs = { id * 10 }, visibleEdges = {} } end,
  GetEntryInfo = function() return { definitionID = 5, maxRanks = 3 } end, GetDefinitionInfo = function() return { spellID = 17810 } end }
GetNumTalentTabs = function() return 0 end
GetNumSkillLines = function() return 2 end
GetSkillLineInfo = function(i) if i == 1 then return "Berufe", true end return "Angeln", false, nil, 150, nil, nil, 150 end
C_QuestLog = { GetNumQuestLogEntries = function() return 2 end,
  GetInfo = function(i) if i == 1 then return { isHeader = true, title = "Desolace" } end return { title = "Zentaurenkopfgeld", level = 34, questID = 1384 } end,
  IsComplete = function() return QUEST_DONE or false end, GetQuestObjectives = function() return { { text = "0/10" } } end,
  GetQuestsOnMap = function() return { { questID = 1384, x = 0.5, y = 0.5 } } end }
GetNumTrainerServices = function() return 2 end
GetTrainerServiceInfo = function(i) return "Feuerbrand", 1234, "available", "Rang 4" end
GetTrainerServiceCost = function() return 900 end
GetTrainerServiceLevelReq = function() return 36 end
GetActionInfo = function(slot) if slot == 1 then return "spell", 172 end if slot == 2 then return "macro", 3 end end
GetActionText = function() return nil end
GetBindingKey = function() return "1" end
GetMacroInfo = function() return "Makro", nil, "/cast Verderbnis" end
GetMacroSpell = function() return 172 end
C_BarberShop = { GetAvailableCustomizations = function() return { { options = { { id = 5, currentChoiceIndex = 1, choices = { { id = 77 } } } } } } end }
C_TradeSkillUI = nil
GetTradeSkillLine = function() return nil end
GetNumTradeSkills = function() return 0 end
C_Map = { GetBestMapForUnit = function() return 1443 end, GetPlayerMapPosition = function() return { GetXY = function() return 0.4, 0.6 end } end,
  GetMapInfo = function() return { name = "Desolace" } end, GetMapArtID = function() return 99 end }
CanMerchantRepair = function() return true end
GetRepairAllCost = function() return 5000, true end
RepairAllItems = function(g) REPAIRED = g and "guild" or "own" end
CanGuildBankRepair = function() return false end
GetGuildBankWithdrawMoney = function() return 0 end
QuestGetAutoAccept = function() return false end
AcceptQuest = function() ACCEPTED = (ACCEPTED or 0) + 1 end
CloseQuest = function() end
IsQuestCompletable = function() return true end
GetQuestMoneyToGet = function() return 0 end
CompleteQuest = function() COMPLETED = (COMPLETED or 0) + 1 end
GetNumQuestChoices = function() return CHOICES or 0 end
GetQuestReward = function(n) REWARDED = n end
C_GossipInfo = { GetActiveQuests = function() return { { questID = 5, isComplete = true } } end, GetAvailableQuests = function() return { { questID = 6 } } end,
  SelectActiveQuest = function(id) GOSSIP_ACTIVE = id end, SelectAvailableQuest = function(id) GOSSIP_AVAIL = id end }
RaidNotice_AddMessage = function() end
RaidWarningFrame, ChatTypeInfo = {}, { SYSTEM = {} }
Settings = { RegisterCanvasLayoutCategory = function(p, n) return { p = p, n = n } end, RegisterAddOnCategory = function() SETTINGS_REG = true end }
SlashCmdList = {}
printed = {}
local rawprint = print
print = function(...) local t = {} for i = 1, select("#", ...) do t[#t+1] = tostring(select(i, ...)) end printed[#printed+1] = table.concat(t, " ") end
_G.rawprint = rawprint
-- Endgame / eigene Erfassung
NOW = 1800000000
time = function() return NOW end
tContains = function(t, v) for _, x in ipairs(t) do if x == v then return true end end return false end
COMBATLOG_XPGAIN_QUEST = "Ihr erhaltet %d Erfahrung."
FACTIONS = {
  { name = "Horde", isHeader = true, isCollapsed = false },
  { name = "Orgrimmar", factionID = 76, reaction = 6, currentReactionThreshold = 9000, nextReactionThreshold = 21000, currentStanding = 12000 },
  { name = "Classic", isHeader = true, isCollapsed = true },
}
FACTIONS_HIDDEN = { { name = "Argentumdämmerung", factionID = 529, reaction = 4, currentReactionThreshold = 0, nextReactionThreshold = 3000, currentStanding = 500 } }
local function visibleFactions()
  local out = {}
  for _, f in ipairs(FACTIONS) do
    out[#out + 1] = f
    if f.isHeader and not f.isCollapsed and f.name == "Classic" then for _, h in ipairs(FACTIONS_HIDDEN) do out[#out + 1] = h end end
  end
  return out
end
C_Reputation = {
  GetNumFactions = function() return #visibleFactions() end,
  GetFactionDataByIndex = function(i) return visibleFactions()[i] end,
  ExpandFactionHeader = function(i) visibleFactions()[i].isCollapsed = false end,
  CollapseFactionHeader = function(i) visibleFactions()[i].isCollapsed = true end,
}
INSTANCE = nil
IsInInstance = function() if INSTANCE then return true, "party" end return false, "none" end
GetInstanceInfo = function() if INSTANCE then return INSTANCE, "party", 1, "Normal", 5, 0, false, 389 end return "Kalimdor", "none", 0, "", 0, 0, false, 1 end
GetNumSavedInstances = function() return 1 end
GetSavedInstanceInfo = function() return "Onyxias Hort", 123, 86400, 9, true, false, 0, true, 40, "40 Spieler", 1, 1 end
RequestRaidInfo = function() end
C_CurrencyInfo = { GetCurrencyListSize = function() return 1 end, GetCurrencyListInfo = function() return { name = "Angelaufener Untermine-Real", quantity = 12, maxQuantity = 250 } end }
UnitPVPRank = function() return 0 end
GetPVPRankProgress = function() return 0 end
GetPVPLifetimeStats = function() return 3 end
GetItemCount = function(id) if id == 16309 then return 1 end return 0 end
UnitGUID = function() return "Player-1-1" end
C_MountJournal = {
  GetMountIDs = function() return { 6, 7, 8 } end,
  GetMountInfoByID = function(id) return "Reittier" .. id, 500 + id, 1, false, true, 0, id == 6, false, nil, id == 8, id == 6, id end,
  GetMountInfoExtraByID = function(id) return 1000 + id, "Beschreibung", "|cFFFFD200Händler:|r Ogunaro|nOrgrimmar" end,
}
C_PetJournal = {
  ClearSearchFilter = function() end,
  GetNumPets = function() return 2, 1 end,
  GetPetInfoByIndex = function(i) return "BattlePet-" .. i, 40 + i, i == 1, "", 1, false, false, "Haustier" .. i, 2, 1, 7000 + i, "|cFFFFD200Quelle:|r Händler" end,
  GetDisplayIDByIndex = function(sp) return 9000 + sp end,
}
