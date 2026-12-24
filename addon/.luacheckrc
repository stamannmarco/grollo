-- luacheck-Konfiguration für das Grollo-Addon (WoW Lua 5.1)
std = "lua51"
max_line_length = false
unused_args = false
globals = {
  "GrolloDB", "GrolloOptions", "SLASH_GROLLO1", "SlashCmdList",
  "Grollo_OnAddonCompartmentClick", "Grollo_OnAddonCompartmentEnter", "Grollo_OnAddonCompartmentLeave",
}
read_globals = {
  -- Lua-Erweiterungen von WoW
  "strtrim", "tinsert", "date", "time", "debugstack", "issecretvalue", "unpack", "print",
  -- Frames & UI
  "CreateFrame", "UIParent", "WorldFrame", "Minimap", "GameTooltip", "UISpecialFrames", "BackdropTemplateMixin",
  "RaidNotice_AddMessage", "RaidWarningFrame", "MerchantFrame", "LeaPlusDB", "ChatTypeInfo", "SettingsPanel", "HideUIPanel", "Settings",
  "GetCursorPosition", "GetMinimapShape", "PlaySound", "ReloadUI", "InCombatLockdown",
  "IsShiftKeyDown", "IsControlKeyDown", "GetLocale", "GetAddOnMetadata", "C_AddOns", "GetCoinTextureString",
  -- Endgame & eigene Erfassung
  "C_Reputation", "GetNumFactions", "GetFactionInfo", "ExpandFactionHeader", "CollapseFactionHeader", "tContains",
  "IsInInstance", "GetInstanceInfo", "GetNumSavedInstances", "GetSavedInstanceInfo", "RequestRaidInfo", "C_CurrencyInfo",
  "UnitPVPRank", "GetPVPRankInfo", "GetPVPRankProgress", "GetPVPLifetimeStats", "GetItemCount", "UnitGUID",
  "COMBATLOG_XPGAIN_QUEST", "C_Timer",
  "C_MountJournal", "C_PetJournal", "GetNumCompanions", "GetCompanionInfo",
  -- Spieler & Gegenstände
  "UnitName", "UnitClass", "UnitRace", "UnitLevel", "UnitSex", "UnitFactionGroup", "UnitXP", "UnitXPMax", "UnitExists",
  "UnitCreatureFamily", "UnitStat", "UnitArmor", "UnitHealthMax", "UnitPowerMax", "UnitAttackPower", "UnitCharacterPoints",
  "GetXPExhaustion", "GetMoney", "GetRealZoneText", "GetSubZoneText", "GetRealmName",
  "GetCritChance", "GetDodgeChance", "GetParryChance", "GetBlockChance", "GetSpellCritChance", "GetSpellBonusDamage", "GetSpellBonusHealing",
  "C_Item", "GetItemInfo", "GetItemStats", "C_Container", "GetContainerNumSlots", "GetContainerItemInfo", "UseContainerItem",
  "GetInventoryItemLink", "GetInventoryItemDurability",
  "C_Spell", "GetSpellInfo", "GetSpellDescription", "GetSpellSubtext", "IsPlayerSpell", "IsSpellKnown",
  "C_SpellBook", "Enum", "BOOKTYPE_PET", "BOOKTYPE_SPELL", "GetSpellBookItemName", "GetSpellName", "GetSpellBookItemInfo",
  "GetNumSpellTabs", "GetSpellTabInfo", "HasPetSpells",
  "C_ClassTalents", "C_Traits", "GetNumTalentTabs", "GetTalentTabInfo", "GetNumTalents", "GetTalentInfo",
  "GetNumSkillLines", "GetSkillLineInfo", "GetProfessions", "GetProfessionInfo",
  "C_QuestLog", "GetQuestLogTitle", "GetNumQuestLogEntries",
  "GetNumTrainerServices", "GetTrainerServiceInfo", "GetTrainerServiceCost", "GetTrainerServiceLevelReq",
  "GetActionInfo", "GetActionText", "GetBindingKey", "GetMacroIndexByName", "GetMacroInfo", "GetMacroSpell",
  "C_BarberShop", "C_TradeSkillUI", "GetTradeSkillLine", "GetNumTradeSkills", "GetTradeSkillInfo",
  "GetTradeSkillNumReagents", "GetTradeSkillReagentInfo", "C_Timer", "C_Map",
  "CanMerchantRepair", "GetRepairAllCost", "RepairAllItems", "CanGuildBankRepair", "GetGuildBankWithdrawMoney",
  -- Quests
  "QuestGetAutoAccept", "CloseQuest", "AcceptQuest", "IsQuestCompletable", "GetQuestMoneyToGet", "CompleteQuest",
  "GetNumQuestChoices", "GetQuestReward", "C_GossipInfo", "GetNumActiveQuests", "GetActiveTitle", "SelectActiveQuest",
  "GetNumAvailableQuests", "SelectAvailableQuest",
  "C_AuctionHouse", "GetItemInfoInstant",
  "_G",
}
