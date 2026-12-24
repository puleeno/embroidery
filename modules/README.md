# Lua OOP Module System

Rust cung cấp runtime + OOP bootstrap (`crates/lua/src/oop.rs`), Lua định nghĩa class/instance và đăng ký extension qua facade `embroidery.*`.

## Core OOP (LuaJIT / Lua 5.1)

```lua
local Mixin = { shout = function(self, s) return string.upper(s) end }

local Base = class("Base")
function Base:init(name) self.name = name end

local Child = class("Child", Base)      -- hoặc Base:extend("Child")
Child:include(Mixin)                    -- mixin composition

function Child:describe()
  return self.name .. "/" .. self:super_method("describe")(self)
end

local obj = Child("demo")
obj:is_a("Child")      -- true
obj:ancestors()        -- { "Child", "Base", "Object" }
obj:methods()          -- danh sách method kế thừa
obj:to_table()         -- export data fields
```

- `class(name, parent?)` / `Object` / `is_class(v)` / `is_instance(v)` / `class_of(name)` / `class_list()`
- `Object:define(name, fn)` để đăng ký method từ Rust (`LuaClass::define_method`)
- `LuaClass` / `LuaObject` trong Rust (`embroidery_lua::oop`) để thao tác class/instance từ phía Rust

## Base classes cho module động

`embroidery.oop` cung cấp:

| Class | Mục đích | Đăng ký vào |
|---|---|---|
| `Module` | Base module, có `register`, `boot`, `shutdown`, `register_post_type`, `register_product`, `register_extension`, `add_action`, `add_filter` | – |
| `Provider` | Base provider, `dispatch(action, payload, meta)` → gọi method tương ứng | theo `register_key` |
| `PaymentProvider` | `create_intent`, `capture`, `refund`, `verify_webhook` | `payment_gateway` |
| `ShippingProvider` | `quote_rates`, `create_shipment`, `track`, `cancel` | `shipping_provider` |
| `TaxProvider` | `calculate`, `validate_tax_id` | `tax_calculator` |
| `BillingProvider` | `prepare_invoice_data`, `issue_invoice` | `billing_provider` |
| `InvoiceProvider` | `next_number`, `render` | `invoice_provider` |
| `TaxDeclarationProvider` | `collect_period`, `build_report`, `submit` | `tax_declaration_provider` |
| `SalesModule` | module bán hàng (`create_order`, ... qua `handlers`) | `sales` extension |
| `PostTypeModule` / `ProductModule` | đăng ký post type / product từ `self.post_type` | `post_type` / `product` |

Ví dụ provider (`modules/payment_manual.lua`):

```lua
local ManualBankTransfer = class("ManualBankTransfer", embroidery.oop.PaymentProvider)
ManualBankTransfer.id = "manual_bank"
ManualBankTransfer.name = "Manual Bank Transfer"

function ManualBankTransfer:create_intent(payload, meta)
  return { intent_id = "mb_" .. tostring(payload.order_id), status = "pending" }
end

return ManualBankTransfer()
```

Module có thể `return Class()` (instance), `return Class` (class), `return { InstanceA(), InstanceB() }`, hoặc table phẳng có `register(ctx)` (tương thích cũ).

## File & runtime

- Mặc định quét `modules/` (`LUA_MODULES_DIR`), hỗ trợ sidecar `<name>.module.json` (manifest: `name`, `version`, `capabilities`, `description`, `entrypoint`).
- Runtime chạy trên thread riêng (`LuaDispatcher`) vì `mlua` state không `Send/Sync`.

## API

| Method | Path | Mô tả |
|---|---|---|
| GET | `/api/extensions/summary` | Registry + danh sách class/instance OOP |
| GET | `/api/extensions/oop` | Classes + instances OOP |
| POST | `/api/extensions/dispatch` | `{kind, provider_id, action, payload}` |
| POST | `/api/extensions/eval` | `{code, name}` — chạy Lua động, tự đăng ký class/instance trả về |
| POST | `/api/extensions/reload` | Reload modules từ `LUA_MODULES_DIR` |
| POST | `/api/extensions/hooks/{name}` | Chạy Lua hook/filter đã đăng ký (`{payload, filter}`) |

Ví dụ eval động:

```bash
curl -X POST http://localhost:8080/api/extensions/eval \
  -H 'Content-Type: application/json' \
  -d '{"name":"gateway.lua","code":"local G = class(\"LiveGateway\", embroidery.oop.PaymentProvider); G.id = \"live_gw\"; function G:create_intent(p) return { ok = true, amount = p.amount } end; return G()"}'

curl -X POST http://localhost:8080/api/extensions/dispatch \
  -H 'Content-Type: application/json' \
  -d '{"kind":"payment","provider_id":"live_gw","action":"create_intent","payload":{"amount":100}}'
```
