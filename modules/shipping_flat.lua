-- Lua OOP module: flat-rate shipping provider.
local FlatRateShipping = class("FlatRateShipping", embroidery.oop.ShippingProvider)

FlatRateShipping.id = "flat_rate"
FlatRateShipping.name = "Flat Rate Shipping"
FlatRateShipping.settings = { base_rate = 5.0, free_threshold = 100.0 }

function FlatRateShipping:quote_rates(payload, meta)
  local subtotal = tonumber(payload.subtotal or 0)
  local rate = subtotal >= self.settings.free_threshold and 0 or self.settings.base_rate
  return { rates = { { service = "standard", cost = rate, currency = "USD" } }, provider = self.id }
end

function FlatRateShipping:create_shipment(payload, meta)
  return { shipment_id = "shp_" .. tostring(payload.order_id or "draft"), status = "label_created" }
end

function FlatRateShipping:track(payload, meta)
  return { tracking_id = payload.tracking_id, status = "in_transit" }
end

function FlatRateShipping:cancel(payload, meta)
  return { cancelled = true, shipment_id = payload.shipment_id }
end

return FlatRateShipping()
