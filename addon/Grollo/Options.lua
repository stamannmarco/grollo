-- Grollo: Einstellungsfenster (Rechtsklick auf den Minimap-Button oder /grollo).
-- Aufbau angelehnt an Leatrix Plus: Schalter mit kurzer Erklärung im Tooltip, klare Gruppen.
local _, ns = ...
local L = ns.L

local frame
local checks = {}

local GOLD = { 0.91, 0.69, 0.29 }

local function header(parent, text, x, y)
  local fs = parent:CreateFontString(nil, "OVERLAY", "GameFontNormal")
  fs:SetPoint("TOPLEFT", x, y)
  fs:SetText(text)
  fs:SetTextColor(GOLD[1], GOLD[2], GOLD[3])
  local line = parent:CreateTexture(nil, "ARTWORK")
  line:SetColorTexture(GOLD[1], GOLD[2], GOLD[3], 0.25)
  line:SetSize(240, 1)
  line:SetPoint("TOPLEFT", fs, "BOTTOMLEFT", 0, -3)
  return fs
end

-- Schalter: key = Einstellung, apply = was beim Umschalten passiert (optional)
local function check(parent, key, label, tip, x, y, apply)
  local cb = CreateFrame("CheckButton", nil, parent, "UICheckButtonTemplate")
  cb:SetSize(24, 24)
  cb:SetPoint("TOPLEFT", x, y)
  local fs = cb:CreateFontString(nil, "OVERLAY", "GameFontHighlight")
  fs:SetPoint("LEFT", cb, "RIGHT", 2, 0)
  fs:SetText(label)
  cb:SetHitRectInsets(0, -fs:GetStringWidth() - 4, 0, 0)
  cb:SetScript("OnClick", function(self)
    local v = self:GetChecked() and true or false
    if apply then apply(v) else ns.opt()[key] = v end
    PlaySound(v and 856 or 857) -- SOUNDKIT.IG_MAINMENU_OPTION_CHECKBOX_ON/OFF
  end)
  cb:SetScript("OnEnter", function(self)
    GameTooltip:SetOwner(self, "ANCHOR_RIGHT")
    GameTooltip:SetText(label, 1, 1, 1)
    GameTooltip:AddLine(tip, nil, nil, nil, true)
    GameTooltip:Show()
  end)
  cb:SetScript("OnLeave", function() GameTooltip:Hide() end)
  checks[key] = cb
  return cb
end

local function button(parent, text, w, onClick)
  local b = CreateFrame("Button", nil, parent, "UIPanelButtonTemplate")
  b:SetSize(w, 24)
  b:SetText(text)
  b:SetScript("OnClick", onClick)
  return b
end

function ns.SyncOptions()
  if not frame then return end
  local o = ns.opt()
  for key, cb in pairs(checks) do cb:SetChecked(o[key] and true or false) end
  frame.status:SetText(ns.isDirty() and ("|cffffd100" .. L.mmDirty:format(ns.dirtyText()) .. "|r") or ("|cff80d880" .. L.mmClean .. "|r"))
  frame.last:SetText(L.mmLast:format(ns.ago(o.lastSave)))
end

local function create()
  if frame then return frame end
  local f = CreateFrame("Frame", "GrolloOptionsFrame", UIParent, BackdropTemplateMixin and "BackdropTemplate" or nil)
  f:SetSize(580, 400)
  f:SetPoint("CENTER")
  f:SetFrameStrata("DIALOG")
  f:SetToplevel(true)
  f:SetMovable(true); f:EnableMouse(true); f:SetClampedToScreen(true)
  f:RegisterForDrag("LeftButton")
  f:SetScript("OnDragStart", f.StartMoving)
  f:SetScript("OnDragStop", f.StopMovingOrSizing)
  if f.SetBackdrop then
    f:SetBackdrop({ bgFile = "Interface\\Buttons\\WHITE8x8", edgeFile = "Interface\\Buttons\\WHITE8x8", edgeSize = 1 })
    f:SetBackdropColor(0.055, 0.055, 0.075, 0.96)
    f:SetBackdropBorderColor(0.55, 0.42, 0.18, 1)
  end
  tinsert(UISpecialFrames, "GrolloOptionsFrame") -- ESC schließt

  -- Kopf
  local band = f:CreateTexture(nil, "BACKGROUND", nil, 1)
  band:SetColorTexture(0.1, 0.085, 0.06, 1)
  band:SetPoint("TOPLEFT", 1, -1); band:SetPoint("TOPRIGHT", -1, -1); band:SetHeight(56)
  local logo = f:CreateTexture(nil, "ARTWORK")
  logo:SetSize(40, 40); logo:SetPoint("TOPLEFT", 14, -8); logo:SetTexture(ns.ICON)
  local title = f:CreateFontString(nil, "OVERLAY", "GameFontNormalHuge")
  title:SetPoint("TOPLEFT", logo, "TOPRIGHT", 10, -2)
  title:SetText("GROLLO")
  title:SetTextColor(GOLD[1], GOLD[2], GOLD[3])
  local sub = f:CreateFontString(nil, "OVERLAY", "GameFontDisableSmall")
  sub:SetPoint("TOPLEFT", title, "BOTTOMLEFT", 0, -3)
  sub:SetText(L.optSubtitle .. "  ·  v" .. ns.VERSION)
  local close = CreateFrame("Button", nil, f, "UIPanelCloseButton")
  close:SetPoint("TOPRIGHT", -2, -2)

  -- linke Spalte: Schalter
  local x1, x2 = 20, 300
  header(f, L.secMerchant, x1, -72)
  check(f, "sell", L.sSell, L.sSellTip, x1, -92)
  check(f, "repair", L.sRepair, L.sRepairTip, x1, -116)
  check(f, "guildRepair", L.sGuild, L.sGuildTip, x1 + 18, -140)

  header(f, L.secQuests, x1, -176)
  check(f, "questAccept", L.sAccept, L.sAcceptTip, x1, -196)
  check(f, "questTurnIn", L.sTurnIn, L.sTurnInTip, x1, -220)

  header(f, L.secDisplay, x1, -256)
  check(f, "tips", L.sTips, L.sTipsTip, x1, -276, function(v) ns.ShowTips(v) end)
  check(f, "minimap", L.sMinimap, L.sMinimapTip, x1, -300, function(v) ns.SetMinimapShown(v) end)
  check(f, "notify", L.sNotify, L.sNotifyTip, x1, -324)

  -- rechte Spalte: Grollo-App
  header(f, L.secApp, x2, -72)
  local info = f:CreateFontString(nil, "OVERLAY", "GameFontHighlightSmall")
  info:SetPoint("TOPLEFT", x2, -94); info:SetWidth(258); info:SetJustifyH("LEFT")
  info:SetText(L.appInfo)
  f.status = f:CreateFontString(nil, "OVERLAY", "GameFontHighlightSmall")
  f.status:SetPoint("TOPLEFT", info, "BOTTOMLEFT", 0, -12); f.status:SetWidth(258); f.status:SetJustifyH("LEFT")
  f.last = f:CreateFontString(nil, "OVERLAY", "GameFontDisableSmall")
  f.last:SetPoint("TOPLEFT", f.status, "BOTTOMLEFT", 0, -6)
  local save = button(f, L.btnSave, 170, function() ns.SaveAndReload() end)
  save:SetPoint("TOPLEFT", x2, -232)
  local scan = button(f, L.btnScan, 120, function() ns.ScanNow(); ns.SyncOptions() end)
  scan:SetPoint("LEFT", save, "RIGHT", 6, 0)

  -- Fuß
  local foot = f:CreateFontString(nil, "OVERLAY", "GameFontDisableSmall")
  foot:SetPoint("BOTTOMLEFT", 16, 14)
  foot:SetText(L.footer)
  local done = button(f, L.btnClose, 100, function() f:Hide() end)
  done:SetPoint("BOTTOMRIGHT", -14, 10)

  f:SetScript("OnShow", ns.SyncOptions)
  f:Hide()
  frame = f
  return f
end

function ns.ToggleOptions()
  local f = create()
  if f:IsShown() then f:Hide() else f:Show() end
end

-- Eintrag in den Spiel-Einstellungen (Optionen > AddOns), führt zum Grollo-Fenster
function ns.RegisterBlizzardOptions()
  if not (Settings and Settings.RegisterCanvasLayoutCategory and Settings.RegisterAddOnCategory) then return end
  pcall(function()
    local p = CreateFrame("Frame")
    p.name = "Grollo"
    local t = p:CreateFontString(nil, "OVERLAY", "GameFontNormalLarge")
    t:SetPoint("TOPLEFT", 16, -16); t:SetText("Grollo")
    local d = p:CreateFontString(nil, "OVERLAY", "GameFontHighlight")
    d:SetPoint("TOPLEFT", t, "BOTTOMLEFT", 0, -8); d:SetWidth(520); d:SetJustifyH("LEFT")
    d:SetText(L.optSubtitle .. ". " .. L.appInfo)
    -- Blizzards Einstellungsfenster nicht selbst schließen (das ist geschützt); unser Fenster liegt darüber
    local b = button(p, L.openOptions, 220, function()
      local o = create(); o:SetFrameStrata("FULLSCREEN_DIALOG"); o:Show(); o:Raise()
    end)
    b:SetPoint("TOPLEFT", d, "BOTTOMLEFT", 0, -14)
    local cat = Settings.RegisterCanvasLayoutCategory(p, "Grollo")
    Settings.RegisterAddOnCategory(cat)
  end)
end
