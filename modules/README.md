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

## Dashboard contributions (SPA tại `/dashboard`)

Dashboard SPA có router riêng (History API) và kiến trúc contribution để module đăng ký menu, màn hình, widget. Module khai báo trong `<name>.module.json` dưới khoá `dashboard`:

```json
{
  "name": "catalog",
  "dashboard": {
    "menus": [
      { "id": "catalog", "title": "Catalog", "route": "/catalog", "permission": "dashboard:view", "order": 40 }
    ],
    "screens": [
      { "id": "catalog.products", "title": "Catalog products", "route": "/catalog", "script": "catalog.dashboard.js", "entry": "catalog.products" }
    ],
    "widgets": [
      { "id": "catalog.overview", "title": "Catalog module", "screen": "overview", "region": "main", "script": "catalog.dashboard.js", "entry": "catalog.overview" }
    ]
  }
}
```

| Field | Ý nghĩa |
|---|---|
| `menus[]` | Mục sidebar: `id`, `title`, `icon`, `route`, `permission`, `order`, `section` |
| `screens[]` | Route SPA riêng: `id`, `title`, `route` (hỗ trợ `:param`), `script`, `entry`, `permission`. Screen không có `script` nhưng có `regions[]` sẽ là **composite screen** để các module khác đóng góp widget |
| `widgets[]` | Panel của module đặt vào slot `screen + region` (ví dụ `overview.main`), chạy isolated |

### Isolated module JS

Script dashboard của module chạy trong iframe `sandbox="allow-scripts"` (opaque origin, CSP chặn network/DOM cha). Module không gọi `fetch` trực tiếp mà dùng bridge:

```js
dashboard.register('catalog.products', async function (root, ctx) {
  const items = await dashboard.api.get('/api/v1/products');
  root.innerHTML = '...';
});
```

Bridge API (Command pattern, xử lý tại host):

| API | Mô tả |
|---|---|
| `dashboard.register(id, fn)` | Đăng ký handler cho screen/widget entry |
| `dashboard.api.get/post/put/del/request` | Gọi `/api/*` qua host (token gắn tự động) |
| `dashboard.navigate(route, opts)` / `dashboard.open(...)` | Điều hướng route dashboard |
| `dashboard.openModule({ module, screen?, view? })` | Mở chức năng của module khác; `view: 'workspace'` mở cạnh nhau trong Workspace |
| `dashboard.events.emit(name, payload)` / `on(name, fn)` | Trao đổi giữa các module qua host EventBus |
| `dashboard.storage.get/set/remove(key)` | Lưu trữ riêng, namespaced theo module |
| `dashboard.toast(message, type)` | Thông báo trên dashboard |

- Nhiều module cùng một màn hình: dùng `widgets` vào screen/region (`overview` có `main`/`side`) hoặc màn hình **Workspace** (`/dashboard/workspace?panels=screenA,screenB`).
- API host: `GET /api/dashboard/registry`, `POST /api/dashboard/refresh`, `GET /api/dashboard/modules/{module}/asset/{file}` (chỉ phục vụ file script đã khai báo trong manifest).

## Smart filters & lazy hooks

Module có thể can thiệp vào `<head>`, body, footer scripts và response headers bằng `hooks.add_filter(name, handler, options)` (hoặc `self:add_filter(...)` trong class `Module`).

| Hook point | Handler nhận | Trả về | Vị trí chèn |
|---|---|---|---|
| `document.head` | `(fragment, ctx)` | fragment HTML mới | trước `</head>` |
| `document.body_start` | `(fragment, ctx)` | fragment HTML mới | sau thẻ mở `<body>` |
| `document.body_end` | `(fragment, ctx)` | fragment HTML mới | trước `</body>` |
| `document.footer_scripts` | `(fragment, ctx)` | fragment HTML mới | trước `</body>` (sau `document.body_end`) |
| `response.headers` | `(headers, ctx)` | bảng headers mới | response HTTP (mọi route) |

`options` có thể là số `priority` hoặc bảng `{ priority = number, when = {...} }`. Predicate `when` hỗ trợ `path`, `paths`, `path_prefix`, `path_prefixes`, `method`, `content_type`, `status`; filter chỉ chạy khi tất cả điều kiện khai báo đều khớp. Với `response.headers`, gán giá trị `nil` (JSON `null`) để xoá header.

```lua
hooks.add_filter("document.head", function(fragment, ctx)
  return fragment .. '<meta name="robots" content="index">'
end, { priority = 10, when = { path = "/", method = "GET" } })

hooks.add_filter("document.footer_scripts", function(fragment, ctx)
  return fragment .. '<script src="/assets/js/analytics.js" defer></script>'
end, 20)

hooks.add_filter("response.headers", function(headers, ctx)
  headers["X-Frame-Options"] = "SAMEORIGIN"
  return headers
end, { when = { content_type = "text/html" } })
```

Hiệu năng: registry dùng lazy plan cache theo từng hook point. Nếu không module nào đăng ký một hook point, hook đó không được gọi, không serialize HTML/context và không gọi Lua runtime. Nếu tất cả filter của một point bị predicate loại, runtime bên ngoài cũng không được gọi. Khi reload module (`POST /api/extensions/reload`), các filter Lua cũ được xoá trước khi đăng ký lại.
