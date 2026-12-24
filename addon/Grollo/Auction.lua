-- Grollo: Auktionshaus lesen. Ein Klick auf den Knopf am AH-Fenster holt einmal alle Angebote (dafür hat WoW eine
-- eigene Funktion, erlaubt alle 15 Minuten) und merkt sich, was für diesen Char ein Upgrade wäre, dazu Preise von
-- Material und Verzauberungen. Grollo bietet und kauft nichts.
local _, ns = ...
local L, call = ns.L, ns.call

local WAIT = 15 * 60
local MAIN = { INVTYPE_2HWEAPON = 16, INVTYPE_STAFF = 16 }
local button, state

local AH = C_AuctionHouse
local GetInstant = (C_Item and C_Item.GetItemInfoInstant) or GetItemInfoInstant

local function setText(t) if button then button:SetText(t) end end
local function finish(msg)
  state = nil
  setText(L.ahButton)
  if msg then ns.print(msg) end
end

-- je Platz die besten Funde behalten: die mit dem größten Gewinn und die besten, die man sich leisten kann
local function pick(list, money)
  table.sort(list, function(a, b) if a.gain ~= b.gain then return a.gain > b.gain end return a.buyout < b.buyout end)
  local out, afford = {}, 0
  for i, it in ipairs(list) do
    local cheap = it.buyout <= money
    if i <= 6 or (cheap and afford < 8) then out[#out + 1] = it; if cheap then afford = afford + 1 end end
  end
  return out
end

local function store(st)
  local db = ns.db()
  local money = (db.character or {}).moneyCopper or call(GetMoney) or 0
  local bySlot, items = {}, {}
  for _, it in pairs(st.best) do bySlot[it.slot] = bySlot[it.slot] or {}; table.insert(bySlot[it.slot], it) end
  for _, list in pairs(bySlot) do for _, it in ipairs(pick(list, money)) do items[#items + 1] = it end end
  db.ah = { time = time(), auctions = st.total, items = items, prices = st.prices }
  ns.markDirty("ah")
  finish(L.ahDone:format(st.total, #items))
end

-- Schritt 2: Kandidaten genau ansehen. Fehlen dem Spiel noch Daten zum Gegenstand, später noch einmal.
local function checkGear(st)
  if state ~= st then return end
  local again, n = {}, 0
  while #st.queue > 0 and n < 40 do
    local c = table.remove(st.queue)
    n = n + 1
    local link = call(AH.GetReplicateItemLink, c.i)
    local name, minLevel, quality
    if link then
      local nm, _, q, _, ml = call(ns.GetItemInfo, link)
      name, quality, minLevel = nm, q, ml
    end
    if not name then
      if c.tries < 6 then
        c.tries = c.tries + 1
        if C_Item and C_Item.RequestLoadItemDataByID then pcall(C_Item.RequestLoadItemDataByID, c.id) end
        again[#again + 1] = c
      end
    elseif (quality or 0) >= 2 and (minLevel or 0) <= st.level + 2 then
      local key = link:match("item:[%-%d:]+") or link
      local old = st.best[key]
      if old then
        if c.buyout < old.buyout then old.buyout = c.buyout end
      elseif not st.seen[key] then
        st.seen[key] = true
        local it = ns.ItemData(link, c.count)
        if it and it.red and ns.Wearable(it) then
          local gain = ns.ItemScore(it, st.w) - (st.have[c.slot] or 0)
          if gain > 0.5 then
            it.buyout, it.slot, it.gain = c.buyout, c.slot, gain
            st.best[key] = it
          end
        end
      end
    end
  end
  for _, c in ipairs(again) do st.later[#st.later + 1] = c end
  if #st.queue == 0 and #st.later > 0 then
    st.queue, st.later = st.later, {}
    setText(L.ahWork:format(#st.queue))
    C_Timer.After(1, function() checkGear(st) end)
  elseif #st.queue == 0 then
    store(st)
  else
    if #st.queue % 200 < 40 then setText(L.ahWork:format(#st.queue)) end
    C_Timer.After(0.02, function() checkGear(st) end)
  end
end

-- Schritt 1: alle Angebote durchgehen. Preise merken, Ausrüstung für Schritt 2 vormerken.
local function readList(st)
  if state ~= st then return end
  local stop = math.min(st.pos + 400, st.total)
  for i = st.pos, stop - 1 do
    local _, _, count, _, _, _, _, _, _, buyout, _, _, _, _, _, _, id = call(AH.GetReplicateItemInfo, i)
    if id and buyout and buyout > 0 then
      local _, _, _, loc, _, classID = call(GetInstant, id)
      if classID == 2 or classID == 4 then
        local slots = ns.LOC_SLOTS[loc]
        local slot = MAIN[loc] or (slots and slots[1])
        if slots and slots[2] and (st.have[slots[2]] or 0) < (st.have[slots[1]] or 0) then slot = slots[2] end
        if slot then st.queue[#st.queue + 1] = { i = i, id = id, buyout = buyout, count = count or 1, slot = slot, tries = 0 } end
      elseif classID == 0 or classID == 7 or classID == 8 then
        local each = math.ceil(buyout / math.max(count or 1, 1))
        if not st.prices[id] or each < st.prices[id] then st.prices[id] = each end
      end
    end
  end
  st.pos = stop
  if stop >= st.total then checkGear(st)
  else C_Timer.After(0.02, function() readList(st) end) end
end

function ns.OnAuctionList()
  if not state or state.pos then return end
  local st = state
  st.total = call(AH.GetNumReplicateItems) or 0
  if st.total == 0 then finish(L.ahEmpty); return end
  local db = ns.db()
  st.pos, st.queue, st.later, st.best, st.seen, st.prices, st.have = 0, {}, {}, {}, {}, {}, {}
  for _, e in ipairs(db.equipment or {}) do
    if e.slotId and not e.empty then st.have[e.slotId] = ns.ItemScore(e, st.w) end
  end
  setText(L.ahWork:format(st.total))
  readList(st)
end

function ns.ScanAuctions()
  if state then return end
  if not (AH and AH.ReplicateItems) then ns.print(L.ahNo); return end
  local db, o = ns.db(), ns.opt()
  local rest = WAIT - (time() - (o.lastAuctionScan or 0))
  if rest > 0 then ns.print(L.ahWait:format(math.ceil(rest / 60))); return end
  local w = ns.WeightsFor(db)
  if not w then ns.print(L.ahNo); return end
  local st = { w = w, level = (db.character or {}).level or 1 }
  state = st
  setText(L.ahAsk)
  if not pcall(AH.ReplicateItems) then finish(L.ahNo); return end
  o.lastAuctionScan = time()
  -- kommt nichts zurück (z. B. weil ein anderes Addon gerade erst gescannt hat), nicht ewig warten
  C_Timer.After(60, function() if state == st and not st.pos then finish(L.ahEmpty) end end)
end

function ns.OnAuctionShow()
  if not (AH and AH.ReplicateItems) then return end
  local parent = _G.AuctionHouseFrame
  if not parent then return end
  if not button then
    button = CreateFrame("Button", "GrolloAuctionButton", parent, "UIPanelButtonTemplate")
    button:SetSize(170, 22)
    button:SetPoint("BOTTOMRIGHT", parent, "TOPRIGHT", -4, 2)
    button:SetScript("OnClick", function() ns.run("ah", ns.ScanAuctions) end)
    button:SetScript("OnEnter", function(self)
      GameTooltip:SetOwner(self, "ANCHOR_TOP")
      GameTooltip:AddLine("Grollo")
      GameTooltip:AddLine(L.ahTip, 1, 1, 1, true)
      GameTooltip:Show()
    end)
    button:SetScript("OnLeave", function() GameTooltip:Hide() end)
  end
  if not state then setText(L.ahButton) end
  button:Show()
end

-- Die Angebote sind nur lesbar, solange das Fenster offen ist
function ns.OnAuctionClosed()
  if state then finish(L.ahClosed) end
end
