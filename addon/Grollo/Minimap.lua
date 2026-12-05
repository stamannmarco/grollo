-- Grollo: Minimap-Button.
-- Linksklick speichert die Daten für die App (Oberfläche neu laden), Rechtsklick öffnet die Einstellungen.
-- Ist LibDBIcon schon von einem anderen Addon geladen, meldet sich Grollo dort an. Dann sammeln
-- Button-Sammler (Leatrix Plus, OneForAll u. a.) den Button mit ein. Sonst baut Grollo einen eigenen.
local _, ns = ...
local L = ns.L

local button      -- eigener Button (ohne LibDBIcon)
local ldbButton   -- Button von LibDBIcon
local DBI

function ns.MinimapClick(mouse)
  if mouse == "RightButton" then ns.ToggleOptions(); return end
  if IsControlKeyDown() then ns.ToggleTips(); return end
  if IsShiftKeyDown() then ns.ScanNow(); return end
  ns.SaveAndReload()
end

function ns.FillTooltip(tt)
  tt:AddLine("|cffe8b04aGrollo|r  |cff808080" .. ns.VERSION .. "|r")
  if ns.isDirty() then
    tt:AddLine(L.mmDirty:format(ns.dirtyText()), 1, 0.82, 0.25, true)
  else
    tt:AddLine(L.mmClean, 0.5, 0.85, 0.5, true)
  end
  tt:AddLine(L.mmLast:format(ns.ago(ns.opt().lastSave)), 0.6, 0.6, 0.6)
  tt:AddLine(" ")
  tt:AddLine(L.mmSave, 0.8, 0.8, 0.8)
  tt:AddLine(L.mmOptions, 0.8, 0.8, 0.8)
  tt:AddLine(L.mmScan, 0.8, 0.8, 0.8)
  tt:AddLine(L.mmTips, 0.8, 0.8, 0.8)
  tt:AddLine(L.mmDrag, 0.8, 0.8, 0.8)
end

-- kleiner Punkt am Button: es gibt Änderungen, die die App noch nicht kennt
local function addBadge(b)
  if not b or b.grolloBadge then return end
  local t = b:CreateTexture(nil, "OVERLAY", nil, 7)
  t:SetSize(9, 9)
  t:SetPoint("TOPRIGHT", b, "TOPRIGHT", -3, -3)
  t:SetTexture("Interface\\FriendsFrame\\StatusIcon-Away")
  t:Hide()
  b.grolloBadge = t
end

function ns.UpdateMinimapBadge()
  for _, b in ipairs({ button, ldbButton }) do
    if b and b.grolloBadge then b.grolloBadge:SetShown(ns.isDirty()) end
  end
end

-- Position am Rand der Minimap (rund oder eckig)
local function place()
  if not button then return end
  local a = math.rad(ns.opt().minimapAngle or 215)
  local x, y = math.cos(a), math.sin(a)
  local shape = GetMinimapShape and GetMinimapShape() or "ROUND"
  local w, h = (Minimap:GetWidth() / 2) + 5, (Minimap:GetHeight() / 2) + 5
  if shape == "SQUARE" then
    local m = math.max(math.abs(x), math.abs(y))
    x, y = x / m, y / m
  end
  button:ClearAllPoints()
  button:SetPoint("CENTER", Minimap, "CENTER", x * w, y * h)
end

local function onDragUpdate()
  local mx, my = Minimap:GetCenter()
  local px, py = GetCursorPosition()
  local s = Minimap:GetEffectiveScale()
  px, py = px / s, py / s
  ns.opt().minimapAngle = math.deg(math.atan2(py - my, px - mx)) % 360
  place()
end

local function createOwnButton()
  if button then return button end
  local b = CreateFrame("Button", "GrolloMinimapButton", Minimap)
  b:SetFrameStrata("MEDIUM"); b:SetFrameLevel(8); b:SetSize(31, 31)
  b:RegisterForClicks("AnyUp"); b:RegisterForDrag("LeftButton")
  b:SetHighlightTexture("Interface\\Minimap\\UI-Minimap-ZoomButton-Highlight")
  local overlay = b:CreateTexture(nil, "OVERLAY")
  overlay:SetSize(53, 53); overlay:SetPoint("TOPLEFT")
  overlay:SetTexture("Interface\\Minimap\\MiniMap-TrackingBorder")
  local bg = b:CreateTexture(nil, "BACKGROUND")
  bg:SetSize(20, 20); bg:SetPoint("TOPLEFT", 7, -5)
  bg:SetTexture("Interface\\Minimap\\UI-Minimap-Background")
  local icon = b:CreateTexture(nil, "ARTWORK")
  icon:SetSize(19, 19); icon:SetPoint("TOPLEFT", 6, -5)
  icon:SetTexture(ns.MINIMAP_ICON)
  b.icon = icon
  b:SetScript("OnClick", function(_, mouse) ns.MinimapClick(mouse) end)
  b:SetScript("OnMouseDown", function() icon:SetPoint("TOPLEFT", 7, -6) end)
  b:SetScript("OnMouseUp", function() icon:SetPoint("TOPLEFT", 6, -5) end)
  b:SetScript("OnDragStart", function(self) self:LockHighlight(); self:SetScript("OnUpdate", onDragUpdate); GameTooltip:Hide() end)
  b:SetScript("OnDragStop", function(self) self:UnlockHighlight(); self:SetScript("OnUpdate", nil) end)
  b:SetScript("OnEnter", function(self)
    GameTooltip:SetOwner(self, "ANCHOR_LEFT")
    ns.FillTooltip(GameTooltip)
    GameTooltip:Show()
  end)
  b:SetScript("OnLeave", function() GameTooltip:Hide() end)
  addBadge(b)
  button = b
  place()
  return b
end

function ns.SetMinimapShown(show)
  ns.opt().minimap = show and true or false
  if DBI then
    if show then DBI:Show("Grollo") else DBI:Hide("Grollo") end
    ns.opt().ldbIcon.hide = not show
  elseif show then
    createOwnButton():Show()
  elseif button then
    button:Hide()
  end
  if ns.SyncOptions then ns.SyncOptions() end
end

-- beim Einloggen (alle Addons geladen): LibDBIcon verwenden, wenn vorhanden
function ns.InitMinimap()
  local o = ns.opt()
  local LDB = LibStub and LibStub("LibDataBroker-1.1", true)
  local icons = LibStub and LibStub("LibDBIcon-1.0", true)
  if LDB and icons then
    local ok = pcall(function()
      local obj = LDB:NewDataObject("Grollo", {
        type = "launcher", text = "Grollo", icon = ns.MINIMAP_ICON,
        OnClick = function(_, mouse) ns.MinimapClick(mouse) end,
        OnTooltipShow = function(tt) ns.FillTooltip(tt) end,
      })
      o.ldbIcon = o.ldbIcon or { minimapPos = o.minimapAngle }
      o.ldbIcon.hide = not o.minimap
      icons:Register("Grollo", obj, o.ldbIcon)
      DBI = icons
      ldbButton = icons.GetMinimapButton and icons:GetMinimapButton("Grollo")
      addBadge(ldbButton)
    end)
    if ok then ns.UpdateMinimapBadge(); return end
    DBI = nil
  end
  if o.minimap then createOwnButton():Show() end
  ns.UpdateMinimapBadge()
end
