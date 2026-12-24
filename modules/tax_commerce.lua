-- Lua OOP module: tax, billing, invoice, tax declaration and sales module providers.
local VatCalculator = class("VatCalculator", embroidery.oop.TaxProvider)
VatCalculator.id = "vat_default"
VatCalculator.name = "Default VAT Calculator"
VatCalculator.settings = { rate = 0.1 }

function VatCalculator:calculate(payload, meta)
  local amount = tonumber(payload.amount or 0)
  local tax = amount * self.settings.rate
  return { subtotal = amount, tax = tax, total = amount + tax, rate = self.settings.rate }
end

function VatCalculator:validate_tax_id(payload, meta)
  local id = tostring(payload.tax_id or "")
  return { valid = id ~= "", tax_id = id }
end

local StandardBilling = class("StandardBilling", embroidery.oop.BillingProvider)
StandardBilling.id = "standard_billing"
StandardBilling.name = "Standard Billing"

function StandardBilling:prepare_invoice_data(payload, meta)
  return { buyer = payload.buyer, items = payload.items or {}, currency = payload.currency or "USD" }
end

function StandardBilling:issue_invoice(payload, meta)
  return { issued = true, order_id = payload.order_id, provider = self.id }
end

local SequentialInvoice = class("SequentialInvoice", embroidery.oop.InvoiceProvider)
SequentialInvoice.id = "seq_invoice"
SequentialInvoice.name = "Sequential Invoice"
SequentialInvoice.settings = { prefix = "INV", next = 1001 }

function SequentialInvoice:next_number(payload, meta)
  local num = self.settings.next
  self.settings.next = num + 1
  return { number = string.format("%s-%d", self.settings.prefix, num) }
end

function SequentialInvoice:render(payload, meta)
  return { format = "html", number = payload.number, html = "<h1>Invoice " .. tostring(payload.number or "") .. "</h1>" }
end

local VatDeclaration = class("VatDeclaration", embroidery.oop.TaxDeclarationProvider)
VatDeclaration.id = "vat_declaration"
VatDeclaration.name = "VAT Tax Declaration"

function VatDeclaration:collect_period(payload, meta)
  return { period = payload.period, invoices = payload.invoices or {}, collected = true }
end

function VatDeclaration:build_report(payload, meta)
  return { period = payload.period, output_tax = payload.output_tax or 0, input_tax = payload.input_tax or 0 }
end

function VatDeclaration:submit(payload, meta)
  return { submitted = true, receipt = "decl_" .. tostring(payload.period or "period") }
end

local DirectSales = class("DirectSales", embroidery.oop.SalesModule)
DirectSales.id = "direct_sales"
DirectSales.name = "Direct Sales"
DirectSales.handlers = {
  create_order = "create_order",
  confirm_order = "confirm_order",
}

function DirectSales:create_order(payload, meta)
  return { order_id = "ord_" .. tostring(payload.reference or "new"), status = "pending", items = payload.items or {} }
end

function DirectSales:confirm_order(payload, meta)
  return { order_id = payload.order_id, status = "confirmed" }
end

return {
  VatCalculator(),
  StandardBilling(),
  SequentialInvoice(),
  VatDeclaration(),
  DirectSales(),
}
