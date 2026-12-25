# AI-First Headless CMS Base

## Vision

Embroidery is the base for a one-person business automated by AI. The CMS is
**headless first**: every feature is reachable through a stable REST API. AI is a
first-class consumer and operator of that API, not an add-on.

## Principles

1. **API is the product.** UI (dashboard, editor, themes) only consumes `/api/*`.
2. **Structured content.** Content is stored as typed JSON blocks, not opaque HTML blobs.
3. **AI as operator.** AI agents call the same API with RBAC-scoped tokens.
4. **Events over polling.** State changes emit events that AI and modules can react to.
5. **Pluggable providers.** LLM and search providers are traits, not hard dependencies.
6. **Small core.** Heavy features are modules (Lua) or optional services.

## Base layers

### 1. Content model (structured)

- Entities: Post, Page, Media, Product, ... (existing CMS models).
- `meta: serde_json::Value` holds structured blocks and AI metadata.
- Post types define field schemas (`PostTypeDef.fields`).
- New: a `Block` concept (type + props) stored inside `meta.blocks`.

### 2. Headless delivery API

- Stable envelope: `{ success, data, error }`.
- Collections: `/api/v1/{collection}` with pagination.
- Discovery: `/api/content/collections` lists collections and schemas.
- Content negotiation: JSON by default; HTML only via themes.

### 3. AI layer (`/api/ai/*`)

- `GET  /api/ai/health` — provider status.
- `POST /api/ai/chat` — chat with tool calling (RBAC: `ai:use`).
- `GET  /api/ai/tools` — list CMS capabilities exposed to AI.
- Provider trait: `AiProvider { id, chat(request) }`. Default: `EchoAiProvider`.
- Real providers (OpenAI, etc.) implement the trait in separate modules.

### 4. Agent context

- Conversation state is passed by the client (stateless server).
- Optional persistence via `FileContextStore` for editor contexts.
- Future: `/api/ai/contexts` for long-running agent memory.

### 5. Events and hooks

- Existing hook/filter system (`embroidery_core::hooks`) is the event bus.
- AI actions emit `ai.*` hooks (e.g. `ai.content.generated`).
- Lua modules can subscribe and extend.

### 6. RBAC for AI

- Permission `ai:use` (granted to editor and above).
- AI tool calls are subject to the caller's role.
- Root-only system actions stay root-only.

## Minimal base (implemented)

- `crates/server/src/ai.rs`: models, `AiProvider` trait, `EchoAiProvider`, handlers.
- Routes wired in `router.rs`.
- `ai:use` permission added to RBAC.
- Discovery endpoint `/api/content/collections`.
- Design doc (this file).

## Next steps (not implemented)

- Real LLM provider (OpenAI-compatible) behind the trait.
- Block-based content editor and renderer.
- Webhook delivery for events.
- Agent memory persistence.
- GraphQL or expanded filtering.
