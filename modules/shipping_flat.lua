-- Lua OOP module: shipping providers (flat/flexible/threshold) for commerce checkout.
local function money(v) return math.floor((tonumber(v) or 0) * 100 + 0.5) / 100 end

local FlatRateShipping = class("FlatRateShipping", embroidery.oop.ShippingProvider)
FlatRateShipping.id = "flat_rate"
FlatRateShipping.name = "Flat Rate Shipping"
FlatRateShipping.settings = { base_rate = 5.0, free_threshold = 100.0, currency = "USD" }

function FlatRateShipping:quote_rates(payload, meta)
  local subtotal = money(payload.subtotal or payload.item_total or 0)
  local rate = subtotal >= self.settings.free_threshold and 0 or self.settings.base_rate
  return { rates = { { service = "standard", id = "flat_rate", name = "Standard", cost = money(rate), currency = self.settings.currency } }, provider = self.id }
end
function FlatRateShipping:create_shipment(payload, meta)
  return { shipment_id = "shp_" .. tostring(payload.order_id or "draft"), status = "ready", state = "ready", cost = money(payload.cost or self.settings.base_rate) }
end
function FlatRateShipping:track(payload, meta)
  return { tracking_id = payload.tracking_id or payload.tracking, status = "in_transit", state = "in_transit" }
end
function FlatRateShipping:cancel(payload, meta)
  return { cancelled = true, ok = true, shipment_id = payload.shipment_id, state = "canceled" }
end

local FlexibleRateShipping = class("FlexibleRateShipping", embroidery.oop.ShippingProvider)
FlexibleRateShipping.id = "flexible_rate"
FlexibleRateShipping.name = "Flexible Rate Shipping"
FlexibleRateShipping.settings = { first_item = 10.0, additional_item = 2.0, currency = "USD" }

function FlexibleRateShipping:quote_rates(payload, meta)
  local count = 0
  for _, li in ipairs(payload.line_items or {}) do count = count + (tonumber(li.quantity) or 1) end
  if count == 0 then count = tonumber(payload.item_count) or 1 end
  local cost = self.settings.first_item + math.max(0, count - 1) * self.settings.additional_item
  return { rates = { { id = "flexible_rate", name = "Flexible Rate", cost = money(cost), currency = self.settings.currency, item_count = count } } }
end
function FlexibleRateShipping:create_shipment(payload, meta)
  local q = self:quote_rates(payload, meta); return { shipment_id = "shp_" .. tostring(os.time()), state = "ready", cost = q.rates[1].cost }
end
function FlexibleRateShipping:track(payload, meta) return { tracking = payload.tracking, state = "in_transit" } end
function FlexibleRateShipping:cancel(payload, meta) return { ok = true, state = "canceled" } end

return { FlatRateShipping(), FlexibleRateShipping() }
