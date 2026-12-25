# Embroidery Platform - Headless CMS First

A high-performance, modular headless content management system built in Rust with Lua scripting support and ecommerce capabilities.

## Overview

Embroidery is a **headless CMS first** — all content, data, and functionality is exposed through a REST API. The frontend (dashboard, editor, themes) consumes the headless CMS API; nothing is coupled to a specific presentation layer.

The system provides a complete content management foundation (posts, pages, media, users, comments, categories, tags) combined with a full ecommerce layer (products, variants, orders, carts, customers, payments, shipments, promotions, coupons, inventory, prices).

The system uses a **module architecture** powered by LuaJIT, allowing developers to extend functionality through Lua modules that register post types, extensions, payment gateways, shipping providers, and tax calculators at runtime.

## Architecture

**Headless CMS First** — The core is a pure API backend. All consumers (dashboard, editor, themes, external apps) interact exclusively through the REST API.

```
embroidery/
├── crates/
│   ├── core/          # AppError, App trait, hooks/filters, extensions, app state
│   ├── db/            # Database abstraction (SQLite + PostgreSQL), migrations, seeders, schema builder
│   ├── cms/           # Models, repositories, services for CMS + ecommerce
│   ├── lua/           # LuaJIT runtime, OOP bootstrap, module system, hooks
│   ├── server/        # Actix-web REST API (headless) + dashboard/editor shells
│   └── embroidery/    # Binary entry point, wiring, startup
├── modules/           # Lua modules (catalog, payment, shipping, tax)
└── Cargo.toml         # Workspace root
```

### Consumer Layer (all API-driven)

| Consumer | Description |
|----------|-------------|
| Dashboard SPA | `/dashboard` — JS SPA consuming `/api/*` endpoints |
| Live Editor | `/editor` — Visual editor consuming `/api/*` endpoints |
| Themes | SSR via Luma templates consuming CMS data |
| External Apps | Any HTTP client consuming `/api/v1/*` |

### Workspace Crates

| Crate | Purpose |
|-------|---------|
| `embroidery-core` | Core traits, error types, hooks/filters system, extension registry |
| `embroidery-db` | Dual-backend database (SQLite + PostgreSQL), migrations, seeders |
| `embroidery-cms` | Domain models, repositories, services for CMS and ecommerce |
| `embroidery-lua` | LuaJIT runtime, OOP class system, module loading, `embroidery.*` API facade |
| `embroidery-server` | Actix-web HTTP server, REST routes, middleware |
| `embroidery` | Binary entry point, dependency injection, server startup |

## Features

### Content Management
- Posts, Pages, Media, Users, Categories, Tags, Comments, Settings
- Hook/filter system for extensibility
- Schema builder with migrations and seeders

### Ecommerce
- Products & Variants with SKU, pricing, attributes
- Orders & Line Items with status tracking (pending, processing, completed, cancelled, refunded, failed, on hold)
- Shopping Carts & Cart Items
- Customers & Addresses
- Payments (manual, Stripe, PayPal, COD, bank transfer)
- Shipments with tracking
- Promotions & Coupons (percentage, fixed amount, BOGO, free shipping)
- Inventory management with stock tracking and low-stock alerts
- Multi-currency pricing

### Module System
- LuaJIT-powered scripting with OOP class system
- Modules register: post types, extensions, payment gateways, shipping providers, tax calculators
- Hook/filter integration between Lua and Rust
- Hot-reloadable module loading

### Database
- Dual-backend: SQLite (development) and PostgreSQL (production)
- Dialect-aware query translation (`?N` → `$N` for Postgres)
- Migration system with up/down support
- Seeder framework for initial data

## Building

### Prerequisites

- Rust 1.99+ (Homebrew: `brew install rust`)
- LuaJIT (Homebrew: `brew install luajit`)
- pkg-config

### Build Commands

```bash
export PKG_CONFIG_PATH="/opt/homebrew/lib/pkgconfig:$PKG_CONFIG_PATH"
cargo build
```

### Run

```bash
export PKG_CONFIG_PATH="/opt/homebrew/lib/pkgconfig:$PKG_CONFIG_PATH"
cargo run -- --database-url sqlite://data.db --port 8080
```

### Lint & Test

```bash
export PKG_CONFIG_PATH="/opt/homebrew/lib/pkgconfig:$PKG_CONFIG_PATH"
cargo clippy --all-targets
cargo test
```

## Module Development

Modules live in the `modules/` directory. Each module consists of:

- `module_name.lua` — Lua source implementing the module
- `module_name.module.json` — Manifest with name, version, description, entrypoint

### Module Manifest Example

```json
{
  "name": "catalog",
  "version": "1.0.0",
  "description": "Product catalog module",
  "entrypoint": "catalog.lua",
  "dependencies": []
}
```

### Lua Module API

Modules have access to the `embroidery` global facade:

```lua
-- Register a post type
embroidery.register_post_type("product", { ... })

-- Register an extension
embroidery.register_extension("ecommerce", { ... })

-- Register a payment gateway
embroidery.register_payment_gateway("stripe", { ... })

-- Hook into events
embroidery.add_action("order.created", function(order) ... end)
embroidery.add_filter("price.calculate", function(price) ... end)
```

## API

The server exposes a REST API (Actix-web) with endpoints for:

- `/api/posts` — Content management
- `/api/pages` — Page management
- `/api/products` — Product catalog
- `/api/orders` — Order management
- `/api/carts` — Shopping cart
- `/api/customers` — Customer management
- `/api/payments` — Payment processing
- `/api/shipments` — Shipping management
- `/api/promotions` — Promotions & coupons
- `/api/inventory` — Inventory tracking
- `/api/prices` — Price management

## License

MIT