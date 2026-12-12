-- Grollo: Gewichte für die Ausrüstungs-Bewertung. ERZEUGT aus data/statweights.json (tools/gen_weights.py), nicht von Hand ändern.
local _, ns = ...
ns.WEIGHTS = {
  DRUID = {
    { tree = 1, default = true, w = { int = 0.6, mp5 = 1.5, sp = 1.0, sp_arcane = 0.5, sp_nature = 0.6, spell_crit = 8, spell_hit = 10, spi = 0.4, sta = 0.4 } },
    { tree = 2, default = false, w = { agi = 1.5, ap = 1.0, armor = 0.03, crit = 20, defense = 0.5, dodge = 10, feral_ap = 1.0, hit = 16, sta = 0.8, str = 2.0 } },
    { tree = 3, default = false, w = { heal = 1.0, int = 0.9, mp5 = 2.0, sp = 0.3, spell_crit = 6, spi = 0.7, sta = 0.4 } },
  },
  HUNTER = {
    { tree = 1, default = true, w = { agi = 2.2, ap = 0.1, crit = 22, hit = 18, int = 0.4, mp5 = 1.0, ranged_dps = 14, rap = 1.0, spi = 0.2, sta = 0.6, weapon_dps = 1.0 } },
    { tree = 2, default = false, w = { agi = 2.2, ap = 0.1, crit = 25, hit = 18, int = 0.4, mp5 = 1.0, ranged_dps = 14, rap = 1.0, spi = 0.2, sta = 0.5, weapon_dps = 1.0 } },
    { tree = 3, default = false, w = { agi = 2.5, ap = 0.2, crit = 22, hit = 18, int = 0.4, mp5 = 1.0, ranged_dps = 14, rap = 1.0, spi = 0.2, sta = 0.5, weapon_dps = 1.5 } },
  },
  MAGE = {
    { tree = 1, default = false, w = { int = 0.8, mp5 = 1.5, sp = 1.0, sp_arcane = 0.6, sp_frost = 0.4, spell_crit = 8, spell_hit = 10, spi = 0.4, sta = 0.3, wand_dps = 1.0 } },
    { tree = 2, default = true, w = { int = 0.6, mp5 = 1.2, sp = 1.0, sp_fire = 1.0, spell_crit = 10, spell_hit = 10, spi = 0.2, sta = 0.3, wand_dps = 1.0 } },
    { tree = 3, default = false, w = { int = 0.6, mp5 = 1.2, sp = 1.0, sp_frost = 1.0, spell_crit = 7, spell_hit = 10, spi = 0.3, sta = 0.4, wand_dps = 1.0 } },
  },
  PALADIN = {
    { tree = 1, default = false, w = { heal = 1.0, int = 1.0, mp5 = 2.0, sp = 0.3, sp_holy = 0.3, spell_crit = 8, spi = 0.3, sta = 0.4 } },
    { tree = 2, default = false, w = { agi = 1.0, ap = 0.4, armor = 0.1, block = 8, block_value = 0.6, defense = 2.0, dodge = 15, hit = 8, int = 0.4, parry = 15, sp = 0.6, sp_holy = 0.6, sta = 1.5, str = 1.0, weapon_dps = 4 } },
    { tree = 3, default = true, w = { agi = 1.0, ap = 1.0, armor = 0.02, crit = 22, hit = 18, int = 0.3, mp5 = 0.5, sp = 0.3, sp_holy = 0.3, sta = 0.5, str = 2.0, weapon_dps = 14 } },
  },
  PRIEST = {
    { tree = 1, default = false, w = { heal = 0.4, int = 1.0, mp5 = 1.5, sp = 0.8, sp_holy = 0.5, spell_crit = 6, spell_hit = 6, spi = 0.8, sta = 0.5, wand_dps = 1.0 } },
    { tree = 2, default = false, w = { heal = 0.8, int = 1.0, mp5 = 1.8, sp = 0.6, sp_holy = 0.5, spell_crit = 6, spi = 0.8, sta = 0.5, wand_dps = 1.0 } },
    { tree = 3, default = true, w = { int = 0.6, mp5 = 1.0, sp = 1.0, sp_shadow = 1.0, spell_crit = 4, spell_hit = 10, spi = 0.7, sta = 0.5, wand_dps = 1.0 } },
  },
  ROGUE = {
    { tree = 1, default = false, w = { agi = 2.0, ap = 1.0, crit = 25, hit = 18, ranged_dps = 0.2, sta = 0.5, str = 1.0, weapon_dps = 14 } },
    { tree = 2, default = true, w = { agi = 2.0, ap = 1.0, crit = 22, hit = 20, ranged_dps = 0.2, sta = 0.5, str = 1.0, weapon_dps = 14 } },
    { tree = 3, default = false, w = { agi = 2.0, ap = 1.0, crit = 22, hit = 18, ranged_dps = 0.2, sta = 0.5, str = 1.0, weapon_dps = 14 } },
  },
  SHAMAN = {
    { tree = 1, default = false, w = { int = 0.6, mp5 = 1.5, sp = 1.0, sp_fire = 0.3, sp_nature = 0.9, spell_crit = 9, spell_hit = 9, spi = 0.2, sta = 0.4 } },
    { tree = 2, default = true, w = { agi = 1.0, ap = 1.0, armor = 0.02, crit = 22, hit = 18, int = 0.4, mp5 = 1.0, sp = 0.3, sta = 0.5, str = 2.0, weapon_dps = 14 } },
    { tree = 3, default = false, w = { heal = 1.0, int = 0.9, mp5 = 2.0, sp = 0.4, spell_crit = 7, spi = 0.3, sta = 0.4 } },
  },
  WARLOCK = {
    { tree = 1, default = true, w = { int = 0.4, mp5 = 1.0, sp = 1.0, sp_fire = 0.1, sp_shadow = 0.9, spell_crit = 4, spell_hit = 10, spi = 0.5, sta = 0.4, wand_dps = 1.2 } },
    { tree = 2, default = false, w = { int = 0.4, mp5 = 1.0, sp = 1.0, sp_fire = 0.2, sp_shadow = 0.8, spell_crit = 4, spell_hit = 10, spi = 0.4, sta = 0.6, wand_dps = 1.2 } },
    { tree = 3, default = false, w = { int = 0.5, mp5 = 1.0, sp = 1.0, sp_fire = 0.4, sp_shadow = 0.7, spell_crit = 9, spell_hit = 10, spi = 0.3, sta = 0.4, wand_dps = 1.2 } },
  },
  WARRIOR = {
    { tree = 1, default = true, w = { agi = 1.1, ap = 1.0, armor = 0.02, crit = 22, hit = 18, ranged_dps = 0.3, sta = 0.5, str = 2.0, weapon_dps = 14 } },
    { tree = 2, default = false, w = { agi = 1.1, ap = 1.0, armor = 0.02, crit = 22, hit = 18, ranged_dps = 0.3, sta = 0.5, str = 2.0, weapon_dps = 14 } },
    { tree = 3, default = false, w = { agi = 1.0, ap = 0.4, armor = 0.1, block = 8, block_value = 0.6, defense = 2.0, dodge = 15, hit = 8, parry = 15, sta = 1.5, str = 1.0, weapon_dps = 4 } },
  },
}
