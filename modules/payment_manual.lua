-- Lua OOP module: manual bank transfer payment gateway.
local ManualBankTransfer = class("ManualBankTransfer", embroidery.oop.PaymentProvider)

ManualBankTransfer.id = "manual_bank"
ManualBankTransfer.name = "Manual Bank Transfer"
ManualBankTransfer.settings = { currency = "VND", bank = "Demo Bank" }

function ManualBankTransfer:create_intent(payload, meta)
  return {
    intent_id = "mb_" .. tostring(payload.order_id or "draft"),
    status = "awaiting_transfer",
    amount = payload.amount or 0,
    currency = self.settings.currency,
    instructions = "Transfer to " .. self.settings.bank .. " with order reference",
    provider = self.id,
  }
end

function ManualBankTransfer:capture(payload, meta)
  return { captured = true, reference = payload.reference, provider = self.id }
end

function ManualBankTransfer:refund(payload, meta)
  return { refunded = true, amount = payload.amount or 0, provider = self.id }
end

function ManualBankTransfer:verify_webhook(payload, meta)
  return { valid = payload.signature ~= nil, provider = self.id }
end

return ManualBankTransfer()
