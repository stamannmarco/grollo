-- Grollo: kleines Tipp-Fenster im Spiel. Arbeitet nur mit den eigenen Scan-Daten, braucht die Desktop-App nicht.
local _, ns = ...
local L, call = ns.L, ns.call

local panel

-- Zauber prüfen über die ID (sprachunabhängig), Rückfall: Spell-ID im eigenen Scan.
-- Klassen-Reittiere (Teufelsross, Schlachtross) stehen im Reittier-Journal, nicht im Zauberbuch: dort auch suchen.
local function hasMount(db, id)
  for _, m in ipairs(db.mounts and db.mounts.have or {}) do if m.spell == id then return true end end
  if C_MountJournal and C_MountJournal.GetMountFromSpell then
    local mid = call(C_MountJournal.GetMountFromSpell, id)
    if mid then return select(11, call(C_MountJournal.GetMountInfoByID, mid)) == true end
  end
  return false
end
local function knowsSpell(db, ...)
  for i = 1, select("#", ...) do
    local id = select(i, ...)
    if call(IsPlayerSpell, id) or call(IsSpellKnown, id) or hasMount(db, id) then return true end
    for _, s in ipairs(db.spells or {}) do if s.spellID == id then return true end end
  end
  return false
end
local function itemCount(db, id)
  local n = 0
  for _, b in ipairs(db.bags or {}) do for _, it in ipairs(b.items or {}) do if it.id == id then n = n + (it.count or 1) end end end
  return n
end
local function hasRiding(db)
  if knowsSpell(db, 33388, 33391) then return true end
  -- ein Reittier im Journal heißt: Reiten ist gelernt (in Forever gibt es beides zusammen)
  if db.mounts and db.mounts.have and #db.mounts.have > 0 then return true end
  for _, s in ipairs(db.skills or {}) do if s.name == "Reiten" or s.name == "Riding" then return true end end
  return false
end

local function buildTips()
  local db = ns.db()
  local ch = db.character or {}
  local lvl, class = ch.level or 0, ch.classToken
  local tips = {}
  local function add(color, text) tips[#tips + 1] = "|cff" .. color .. text .. "|r" end

  -- freie Talentpunkte
  local tree = db.talents and db.talents.traits and db.talents.traits.trees and db.talents.traits.trees[1]
  local cur = tree and tree.currency and tree.currency[1]
  if cur and cur.quantity and cur.quantity > 0 then add("ffd100", L.talentFree:format(cur.quantity)) end
  -- fertige Quests
  local done = 0
  for _, q in ipairs(db.quests or {}) do if q.complete then done = done + 1 end end
  if done > 0 then add("4cff4c", L.questsDone:format(done)) end
  -- Hexenmeister: Dämonen (Spell-IDs wie im Spiel), Seelensplitter (Item 6265)
  if class == "WARLOCK" then
    local demons = { { { 697 }, 10, L.voidwalker }, { { 712, 713 }, 20, L.succubus }, { { 691 }, 30, L.felhunter } }
    for _, d in ipairs(demons) do
      if lvl >= d[2] and not knowsSpell(db, unpack(d[1])) then add("ff6060", L.demon:format(d[3], d[2])) end
    end
    local shards = itemCount(db, 6265)
    if shards < 3 then add("b080ff", L.shards:format(shards)) end
  end
  -- Reiten (Teufelsross/Schreckensross, Schlachtross/Streitross)
  if lvl >= 40 and not knowsSpell(db, 5784, 23161, 13819, 23214, 34769) and not hasRiding(db) then
    if class == "WARLOCK" or class == "PALADIN" then add("ff6060", L.mountQuest) else add("ff6060", L.riding) end
  end
  -- Haltbarkeit
  for _, e in ipairs(db.equipment or {}) do
    local a, b = tostring(e.durability or ""):match("(%d+)/(%d+)")
    if a and tonumber(b) > 0 and tonumber(a) / tonumber(b) < 0.3 then add("ff6060", L.repair:format(e.name or "?")); break end
  end
  -- Taschen
  local free = 0
  for _, b in ipairs(db.bags or {}) do free = free + (b.free or 0) end
  if db.bags and free < 4 then add("ffd100", L.bagsFull:format(free)) end
  -- Erholung
  if (ch.restedXP or 0) == 0 and lvl < 60 then add("888888", L.noRest) end
  return tips
end

ns.TipsList = buildTips -- für die Tests

function ns.RefreshTips()
  if not panel or not panel:IsShown() then return end
  local tips = buildTips()
  if #tips == 0 then tips = { "|cff888888" .. L.allDone .. "|r" } end
  for i = 1, 7 do panel.lines[i]:SetText(tips[i] or "") end
  panel:SetHeight(30 + math.min(#tips, 7) * 15)
end

local function createPanel()
  if panel then return panel end
  panel = CreateFrame("Frame", "GrolloTipsFrame", UIParent, BackdropTemplateMixin and "BackdropTemplate" or nil)
  panel:SetSize(280, 60)
  panel:SetFrameStrata("MEDIUM")
  panel:SetMovable(true); panel:EnableMouse(true); panel:SetClampedToScreen(true)
  panel:RegisterForDrag("LeftButton")
  panel:SetScript("OnDragStart", panel.StartMoving)
  panel:SetScript("OnDragStop", function(self)
    self:StopMovingOrSizing()
    local p, _, rp, x, y = self:GetPoint()
    ns.opt().tipsPos = { p, rp, x, y }
  end)
  if panel.SetBackdrop then
    panel:SetBackdrop({ bgFile = "Interface\\Buttons\\WHITE8x8", edgeFile = "Interface\\Buttons\\WHITE8x8", edgeSize = 1 })
    panel:SetBackdropColor(0.05, 0.05, 0.07, 0.85)
    panel:SetBackdropBorderColor(0.55, 0.42, 0.18, 0.9)
  end
  local icon = panel:CreateTexture(nil, "ARTWORK")
  icon:SetSize(14, 14); icon:SetPoint("TOPLEFT", 7, -6); icon:SetTexture(ns.ICON)
  local title = panel:CreateFontString(nil, "OVERLAY", "GameFontNormalSmall")
  title:SetPoint("LEFT", icon, "RIGHT", 4, 0)
  title:SetText("|cffe8b04aGROLLO|r  |cff9a9a9a" .. L.tipsTitle .. "|r")
  local close = CreateFrame("Button", nil, panel, "UIPanelCloseButton")
  close:SetSize(20, 20); close:SetPoint("TOPRIGHT", 1, 1)
  close:SetScript("OnClick", function() ns.ShowTips(false) end)
  panel.lines = {}
  for i = 1, 7 do
    local fs = panel:CreateFontString(nil, "OVERLAY", "GameFontHighlightSmall")
    fs:SetPoint("TOPLEFT", 9, -9 - i * 15)
    fs:SetWidth(262); fs:SetJustifyH("LEFT"); fs:SetWordWrap(false)
    panel.lines[i] = fs
  end
  local pos = ns.opt().tipsPos
  if pos then panel:SetPoint(pos[1], UIParent, pos[2], pos[3], pos[4]) else panel:SetPoint("TOPRIGHT", UIParent, "TOPRIGHT", -220, -220) end
  return panel
end

function ns.ShowTips(show)
  ns.opt().tips = show and true or false
  if show then createPanel(); panel:Show(); ns.RefreshTips()
  elseif panel then panel:Hide() end
  if ns.SyncOptions then ns.SyncOptions() end
end

function ns.ToggleTips() ns.ShowTips(not (panel and panel:IsShown())) end
