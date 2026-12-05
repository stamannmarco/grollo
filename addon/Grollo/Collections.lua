-- Grollo: Sammlung (Reittiere und Haustiere, kontoweit) für die App.
-- Gespeichert werden die gesammelten Einträge und, gekürzt, was noch fehlt (mit Fundort-Text).
local _, ns = ...
local S, ST, call = ns.S, ns.ST, ns.call

local MAX_MISSING = 400

-- Farbcodes und Zeilenumbrüche aus Quelltexten entfernen
local function clean(t)
  t = S(t)
  if type(t) ~= "string" then return nil end
  t = t:gsub("|c%x%x%x%x%x%x%x%x", ""):gsub("|r", ""):gsub("|n", "\n"):gsub("|T.-|t", "")
  return t
end

local function scanMounts()
  local M = C_MountJournal
  if M and M.GetMountIDs and M.GetMountInfoByID then
    local have, missing, total = {}, {}, 0
    for _, id in ipairs(ST(call(M.GetMountIDs)) or {}) do
      local name, spellID, icon, _, _, _, isFavorite, _, _, hide, isCollected, mountID = call(M.GetMountInfoByID, id)
      if name and not hide then
        total = total + 1
        local display, _, source = call(M.GetMountInfoExtraByID, mountID or id)
        local e = { id = mountID or id, name = name, spell = spellID, icon = icon, display = display, fav = isFavorite or nil }
        if isCollected then have[#have + 1] = e
        elseif #missing < MAX_MISSING then e.source = clean(source); missing[#missing + 1] = e end
      end
    end
    return { have = have, missing = missing, total = total, api = "journal" }
  end
  -- ältere Clients: Begleiter-API
  if GetNumCompanions and GetCompanionInfo then
    local have = {}
    for i = 1, (call(GetNumCompanions, "MOUNT") or 0) do
      local creatureID, name, spellID, icon = call(GetCompanionInfo, "MOUNT", i)
      if name then have[#have + 1] = { id = creatureID, name = name, spell = spellID, icon = icon } end
    end
    return { have = have, missing = {}, total = #have, api = "companion" }
  end
end

local function scanPets()
  local P = C_PetJournal
  if P and P.GetNumPets and P.GetPetInfoByIndex then
    call(P.ClearSearchFilter)
    local n, owned = call(P.GetNumPets)
    local have, missing, seen = {}, {}, {}
    for i = 1, (n or 0) do
      local _, speciesID, isOwned, customName, level, favorite, _, speciesName, icon, _, companionID, tooltip = call(P.GetPetInfoByIndex, i)
      if speciesName then
        local display = P.GetDisplayIDByIndex and call(P.GetDisplayIDByIndex, speciesID, 1) or nil
        local e = { species = speciesID, name = speciesName, custom = customName ~= "" and customName or nil, level = level, icon = icon,
          display = display, npc = companionID, fav = favorite or nil }
        if isOwned then have[#have + 1] = e
        elseif not seen[speciesID] and #missing < MAX_MISSING then e.source = clean(tooltip); missing[#missing + 1] = e end
        seen[speciesID] = true
      end
    end
    return { have = have, missing = missing, owned = owned or #have, api = "journal" }
  end
  if GetNumCompanions and GetCompanionInfo then
    local have = {}
    for i = 1, (call(GetNumCompanions, "CRITTER") or 0) do
      local creatureID, name, spellID, icon = call(GetCompanionInfo, "CRITTER", i)
      if name then have[#have + 1] = { npc = creatureID, name = name, spell = spellID, icon = icon } end
    end
    return { have = have, missing = {}, owned = #have, api = "companion" }
  end
end

function ns.ScanCollections(db)
  local m = ns.run("mounts", scanMounts)
  if m then db.mounts = m end
  local p = ns.run("pets", scanPets)
  if p then db.companions = p end
  db.collectionsUpdated = time()
end

-- neu gelernt: kurz warten (das Journal aktualisiert sich verzögert), dann neu einlesen
local f = CreateFrame("Frame")
for _, e in ipairs({ "PLAYER_LOGIN", "NEW_MOUNT_ADDED", "NEW_PET_ADDED", "COMPANION_LEARNED" }) do pcall(f.RegisterEvent, f, e) end
local pending = false
f:SetScript("OnEvent", function(_, event)
  if pending then return end
  pending = true
  C_Timer.After(event == "PLAYER_LOGIN" and 8 or 3, function()
    pending = false
    if InCombatLockdown() then return end
    ns.ScanCollections(ns.db())
    if event ~= "PLAYER_LOGIN" then ns.markDirty("collection") end
  end)
end)
