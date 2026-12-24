-- Grollo: gemeinsame Helfer (sichere API-Aufrufe, Einstellungen, Meldungen)
local addonName, ns = ...
local L = ns.L

ns.VERSION = (C_AddOns and C_AddOns.GetAddOnMetadata and C_AddOns.GetAddOnMetadata(addonName, "Version"))
  or (GetAddOnMetadata and GetAddOnMetadata(addonName, "Version")) or "2"
ns.ICON = "Interface\\AddOns\\Grollo\\Media\\Icon"
ns.MINIMAP_ICON = "Interface\\AddOns\\Grollo\\Media\\MinimapIcon"
ns.errors = {}

-- Secret Values abfangen (die Forever-Engine markiert manche Werte als geheim)
function ns.S(v)
  if type(issecretvalue) == "function" and issecretvalue(v) then return nil end
  return v
end
function ns.ST(t)
  t = ns.S(t)
  if type(t) ~= "table" then return nil end
  return t
end

-- API-Funktion geschützt aufrufen; fehlt sie oder wirft sie, kommt nil zurück
function ns.call(fn, ...)
  if type(fn) ~= "function" then return nil end
  local r = { pcall(fn, ...) }
  if not r[1] then return nil end
  for i = 2, #r do r[i] = ns.S(r[i]) end
  return unpack(r, 2)
end

-- Teilschritt ausführen, Fehler merken statt das ganze Addon zu stoppen
function ns.run(label, fn, ...)
  local args, n = { ... }, select("#", ...)
  local prev = ns.active
  ns.active = label -- für die Meldung, falls WoW dabei etwas blockiert
  local ok, res = xpcall(function() return fn(unpack(args, 1, n)) end,
    function(e) return tostring(e) .. "\n" .. (debugstack and debugstack(2, 4, 0) or "") end)
  ns.active = prev
  if ok then ns.errors[label] = nil; return res end
  ns.errors[label] = res
  return nil
end

function ns.money(c)
  c = c or 0
  if GetCoinTextureString then return GetCoinTextureString(c) end
  return string.format("%dg %ds %dc", c / 10000, (c / 100) % 100, c % 100)
end

function ns.print(msg) print(L.tag .. msg) end

function ns.notice(msg, big)
  ns.print(msg)
  if big and RaidNotice_AddMessage and RaidWarningFrame and ChatTypeInfo then
    pcall(RaidNotice_AddMessage, RaidWarningFrame, msg, ChatTypeInfo["SYSTEM"])
  end
end

-- Einstellungen (kontoweit). Neue Schalter bekommen hier ihren Standardwert.
local DEFAULTS = {
  sell = true, repair = true, guildRepair = false,
  questAccept = false, questTurnIn = false,
  tips = true, minimap = true, notify = true,
  minimapAngle = 215,
}
function ns.opt()
  GrolloOptions = GrolloOptions or {}
  for k, v in pairs(DEFAULTS) do
    if GrolloOptions[k] == nil then GrolloOptions[k] = v end
  end
  return GrolloOptions
end

function ns.db()
  GrolloDB = GrolloDB or {}
  return GrolloDB
end

-- Ungespeicherte Änderungen: was hat sich seit dem letzten Schreiben auf die Platte geändert?
ns.dirty = {}
local CAT_ORDER = { "level", "gear", "talents", "spells", "quests", "skills", "recipes", "trainer", "look", "pet", "bars", "bank", "bags", "gold", "zone", "runs", "collection", "ah" }
function ns.markDirty(cat)
  if not ns.ready or not cat then return end
  if not ns.dirty[cat] then
    ns.dirty[cat] = true
    if ns.UpdateMinimapBadge then ns.UpdateMinimapBadge() end
  end
end
function ns.isDirty() return next(ns.dirty) ~= nil end
function ns.dirtyText()
  local out = {}
  for _, c in ipairs(CAT_ORDER) do if ns.dirty[c] then out[#out + 1] = L["cat_" .. c] or c end end
  return table.concat(out, ", ")
end

-- Zeitpunkt lesbar machen (für "zuletzt gespeichert")
function ns.ago(t)
  if not t then return L.never end
  local d = time() - t
  if d < 90 then return GetLocale() == "deDE" and "gerade eben" or "just now" end
  if d < 3600 then return string.format(GetLocale() == "deDE" and "vor %d Min." or "%d min ago", d / 60) end
  return date("%d.%m. %H:%M", t)
end
