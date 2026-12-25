-- Lua OOP module: tax, billing, invoice, tax declaration and sales/order checkout primitives.
local VatCalculator = class("VatCalculator", embroidery.oop.TaxProvider)
VatCalculator.id = "vat_default"
VatCalculator.name = "Default VAT Calculator"
VatCalculator.settings = {
  rates = {
    { zone = "US-CA", rate = 0.085, included_in_price = false, name = "US-CA Sales Tax" },
    { zone = "VN", rate = 0.10, included_in_price = true, name = "VN VAT" },
    { zone = "DEFAULT", rate = 0.10, included_in_price = false, name = "Default VAT" },
  }
}

local function money(v) return math.floor((tonumber(v) or 0) * 100 + 0.5) / 100 end

local function pick_rate(self, payload)
  local zone = payload.zone or (payload.ship_address and payload.ship_address.country) or "DEFAULT"
  for _, r in ipairs(self.settings.rates) do if r.zone == zone then return r end end
  for _, r in ipairs(self.settings.rates) do if r.zone == "DEFAULT" then return r end end
  return { rate = 0, included_in_price = false, name = "No Tax", zone = zone }
end

function VatCalculator:calculate(payload, meta)
  local amount = money(payload.amount or payload.item_total or 0)
  local r = pick_rate(self, payload)
  local tax = r.included_in_price and money(amount - (amount / (1 + r.rate))) or money(amount * r.rate)
  local total = r.included_in_price and amount or money(amount + tax)
  return { ok = true, subtotal = amount, tax = tax, total = total, rate = r.rate, included_in_price = r.included_in_price, zone = r.zone, name = r.name }
end

function VatCalculator:validate_tax_id(payload, meta)
  local id = tostring(payload.tax_id or "")
  return { valid = #id >= 6, tax_id = id }
end

local StandardBilling = class("StandardBilling", embroidery.oop.BillingProvider)
StandardBilling.id = "standard_billing"
StandardBilling.name = "Standard Billing"

function StandardBilling:prepare_invoice_data(payload, meta)
  local order = payload.order or payload
  return { ok = true, invoice = { order_number = order.number or order.id, buyer = payload.buyer or order.bill_address, email = order.email, line_items = order.line_items or payload.items or {}, item_total = order.item_total, shipment_total = order.shipment_total, tax_total = order.tax_total, adjustment_total = order.adjustment_total, total = order.total, currency = order.currency or payload.currency or "USD" } }
end

function StandardBilling:issue_invoice(payload, meta)
  return { issued = true, order_id = payload.order_id or (payload.order and payload.order.id), provider = self.id }
end

local SequentialInvoice = class("SequentialInvoice", embroidery.oop.InvoiceProvider)
SequentialInvoice.id = "seq_invoice"
SequentialInvoice.name = "Sequential Invoice"
SequentialInvoice.settings = { prefix = "INV", next = 1001 }

function SequentialInvoice:next_number(payload, meta)
  local num = self.settings.next
  self.settings.next = num + 1
  return { number = string.format("%s-%06d", self.settings.prefix, num) }
end

function SequentialInvoice:render(payload, meta)
  local inv = payload.invoice or payload
  return { format = "html", number = inv.number or payload.number, html = "<h1>Invoice " .. tostring(inv.number or payload.number or "") .. "</h1><p>Total: " .. tostring(inv.total or 0) .. " " .. tostring(inv.currency or "") .. "</p>" }
end

local VatDeclaration = class("VatDeclaration", embroidery.oop.TaxDeclarationProvider)
VatDeclaration.id = "vat_declaration"
VatDeclaration.name = "VAT Tax Declaration"

function VatDeclaration:collect_period(payload, meta)
  return { period = payload.period, invoices = payload.invoices or {}, orders = payload.orders or {}, collected = true }
end

function VatDeclaration:build_report(payload, meta)
  local total_tax = 0
  for _, o in ipairs(payload.orders or {}) do total_tax = total_tax + (tonumber(o.tax_total) or 0) end
  return { period = payload.period, output_tax = payload.output_tax or total_tax, input_tax = payload.input_tax or 0, order_count = #(payload.orders or {}) }
end

function VatDeclaration:submit(payload, meta)
  return { submitted = true, receipt = "decl_" .. tostring(payload.period or "period") }
end

local DirectSales = class("DirectSales", embroidery.oop.SalesModule)
DirectSales.id = "direct_sales"
DirectSales.name = "Direct Sales"
DirectSales.handlers = {
  create_order = "create_order",
  add_line_item = "add_line_item",
  set_address = "set_address",
  select_delivery = "select_delivery",
  apply_payment = "apply_payment",
  confirm = "confirm_order",
  complete = "complete_order",
  cancel = "cancel_order",
  recalculate_totals = "recalculate_totals",
}

local function compute_totals(order)
  local item_total = 0
  for _, li in ipairs(order.line_items or {}) do
    li.quantity = tonumber(li.quantity) or 1
    li.price = money(li.price)
    li.total = money(li.price * li.quantity)
    item_total = item_total + li.total
  end
  order.item_total = money(item_total)
  order.shipment_total = money(order.shipment_total)
  order.tax_total = money(order.tax_total)
  order.promo_total = money(order.promo_total)
  order.adjustment_total = money((order.adjustment_total or 0))
  order.total = money(order.item_total + order.shipment_total + order.tax_total + order.adjustment_total + order.promo_total)
  order.payment_total = money(order.payment_total)
  order.balance = money(order.total - order.payment_total)
  return order
end

function DirectSales:create_order(payload, meta)
  local order = { id = payload.id or ("ord_" .. tostring(os.time())), number = payload.number or ("R" .. tostring(os.time())), state = "cart", email = payload.email, currency = payload.currency or "USD", line_items = payload.line_items or {}, payments = {}, shipment_total = 0, tax_total = 0, promo_total = 0, adjustment_total = 0, payment_total = 0 }
  return { ok = true, order = compute_totals(order) }
end
function DirectSales:add_line_item(payload, meta)
  local order = payload.order or { line_items = {} }
  order.line_items = order.line_items or {}
  table.insert(order.line_items, { variant_id = payload.variant_id, sku = payload.sku, name = payload.name, quantity = tonumber(payload.quantity) or 1, price = money(payload.price) })
  return { ok = true, order = compute_totals(order) }
end
function DirectSales:set_address(payload, meta)
  local order = payload.order or {}
  order.ship_address = payload.ship_address or order.ship_address
  order.bill_address = payload.bill_address or payload.ship_address or order.bill_address
  order.email = payload.email or order.email
  if order.state == "cart" and #(order.line_items or {}) > 0 then order.state = "address" end
  if order.state == "address" and order.ship_address then order.state = "delivery" end
  return { ok = true, order = compute_totals(order) }
end
function DirectSales:select_delivery(payload, meta)
  local order = payload.order or {}
  order.shipping_method_id = payload.shipping_method_id
  order.shipment_total = money(payload.shipment_total or payload.cost or 0)
  if order.state == "delivery" then order.state = "payment" end
  return { ok = true, order = compute_totals(order) }
end
function DirectSales:apply_payment(payload, meta)
  local order = payload.order or {}
  order.payments = order.payments or {}
  local p = { id = payload.payment_id or ("pay_" .. tostring(os.time())), payment_method_id = payload.payment_method_id, amount = money(payload.amount or order.total or 0), state = payload.state or "checkout" }
  table.insert(order.payments, p)
  local paid = 0
  for _, x in ipairs(order.payments) do if x.state == "completed" or x.state == "pending" or x.state == "checkout" then paid = paid + money(x.amount) end end
  order.payment_total = money(paid)
  if order.state == "payment" then order.state = "confirm" end
  return { ok = true, order = compute_totals(order), payment = p }
end
function DirectSales:confirm_order(payload, meta)
  local order = payload.order or {}
  if order.state ~= "confirm" and order.state ~= "payment" then return { ok = false, error = "order not ready for confirm", state = order.state } end
  order.state = "confirm"
  return { ok = true, order = compute_totals(order) }
end
function DirectSales:complete_order(payload, meta)
  local order = payload.order or {}
  if order.state ~= "confirm" then return { ok = false, error = "order must be confirmed before completion", state = order.state } end
  order.state = "complete"
  order.completed_at = payload.completed_at or os.date("!%Y-%m-%dT%H:%M:%SZ")
  compute_totals(order)
  order.payment_state = (order.balance <= 0) and "paid" or "balance_due"
  order.shipment_state = "pending"
  return { ok = true, order = order, events = { "order_completed", "reserve_inventory", "finalize_shipment" } }
end
function DirectSales:cancel_order(payload, meta)
  local order = payload.order or {}
  order.state = "canceled"
  order.canceled_at = os.date("!%Y-%m-%dT%H:%M:%SZ")
  return { ok = true, order = order, events = { "release_inventory", "void_payments" } }
end
function DirectSales:recalculate_totals(payload, meta)
  return { ok = true, order = compute_totals(payload.order or {}) }
end

return {
  VatCalculator(),
  StandardBilling(),
  SequentialInvoice(),
  VatDeclaration(),
  DirectSales(),
}
