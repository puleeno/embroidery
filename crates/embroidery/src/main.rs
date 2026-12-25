use embroidery_core::{App, AppConfig, AppError, ExtensionRegistry, HookRegistry, FilterRegistry};
use embroidery_db::{connection::Database, migration::{Migration, MigrationRunner}};
use embroidery_lua::{LuaDispatcher, LuaHooks};
use embroidery_server::Router;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), AppError> {
    tracing_subscriber::fmt::init();

    let config = AppConfig::default();
    let app = Arc::new(App::new(config.clone()));

    let db = Database::connect(&config.database_url).await?;

    let migrations: Vec<Migration> = vec![
        Migration {
            version: "20240101000000".into(),
            name: "create_posts_table".into(),
            up: r#"
                CREATE TABLE IF NOT EXISTS posts (
                    id TEXT PRIMARY KEY,
                    title TEXT NOT NULL,
                    content TEXT NOT NULL,
                    excerpt TEXT,
                    status TEXT NOT NULL DEFAULT 'draft',
                    author_id TEXT NOT NULL,
                    category_id TEXT,
                    featured_image TEXT,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    published_at TEXT,
                    meta TEXT NOT NULL DEFAULT '{}'
                )
            "#.into(),
            down: "DROP TABLE IF EXISTS posts".into(),
        },
        Migration {
            version: "20240101000001".into(),
            name: "create_pages_table".into(),
            up: r#"
                CREATE TABLE IF NOT EXISTS pages (
                    id TEXT PRIMARY KEY,
                    title TEXT NOT NULL,
                    content TEXT NOT NULL,
                    slug TEXT NOT NULL UNIQUE,
                    status TEXT NOT NULL DEFAULT 'draft',
                    author_id TEXT NOT NULL,
                    parent_id TEXT,
                    template TEXT,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    meta TEXT NOT NULL DEFAULT '{}'
                )
            "#.into(),
            down: "DROP TABLE IF EXISTS pages".into(),
        },
        Migration {
            version: "20240101000002".into(),
            name: "create_users_table".into(),
            up: r#"
                CREATE TABLE IF NOT EXISTS users (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    email TEXT NOT NULL UNIQUE,
                    password_hash TEXT NOT NULL,
                    role TEXT NOT NULL DEFAULT 'subscriber',
                    avatar TEXT,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                )
            "#.into(),
            down: "DROP TABLE IF EXISTS users".into(),
        },
        Migration {
            version: "20240101000003".into(),
            name: "create_media_table".into(),
            up: r#"
                CREATE TABLE IF NOT EXISTS media (
                    id TEXT PRIMARY KEY,
                    filename TEXT NOT NULL,
                    original_name TEXT NOT NULL,
                    mime_type TEXT NOT NULL,
                    size INTEGER NOT NULL,
                    url TEXT NOT NULL,
                    path TEXT NOT NULL,
                    author_id TEXT,
                    created_at TEXT NOT NULL,
                    meta TEXT NOT NULL DEFAULT '{}'
                )
            "#.into(),
            down: "DROP TABLE IF EXISTS media".into(),
        },
        Migration {
            version: "20240101000004".into(),
            name: "create_categories_table".into(),
            up: r#"
                CREATE TABLE IF NOT EXISTS categories (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    slug TEXT NOT NULL UNIQUE,
                    description TEXT,
                    parent_id TEXT,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                )
            "#.into(),
            down: "DROP TABLE IF EXISTS categories".into(),
        },
        Migration {
            version: "20240101000005".into(),
            name: "create_tags_table".into(),
            up: r#"
                CREATE TABLE IF NOT EXISTS tags (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    slug TEXT NOT NULL UNIQUE,
                    created_at TEXT NOT NULL
                )
            "#.into(),
            down: "DROP TABLE IF EXISTS tags".into(),
        },
        Migration {
            version: "20240101000006".into(),
            name: "create_comments_table".into(),
            up: r#"
                CREATE TABLE IF NOT EXISTS comments (
                    id TEXT PRIMARY KEY,
                    post_id TEXT NOT NULL,
                    author_id TEXT,
                    author_name TEXT NOT NULL,
                    content TEXT NOT NULL,
                    status TEXT NOT NULL DEFAULT 'pending',
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                )
            "#.into(),
            down: "DROP TABLE IF EXISTS comments".into(),
        },
        Migration {
            version: "20240101000007".into(),
            name: "create_settings_table".into(),
            up: r#"
                CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL,
                    autoload INTEGER NOT NULL DEFAULT 1,
                    updated_at TEXT NOT NULL
                )
            "#.into(),
            down: "DROP TABLE IF EXISTS settings".into(),
        },
    ];

    let runner = MigrationRunner::new(db.clone());
    runner.run(&migrations, 1).await?;

    app.register(db.clone());
    let hooks = Arc::new(HookRegistry::new());
    let filters = Arc::new(FilterRegistry::new());
    app.register((*hooks).clone());

    let extensions = Arc::new(ExtensionRegistry::new());
    app.register(extensions.clone());

    // Legacy hook runtime (kept for existing Lua hook API surface).
    let lua_hooks = LuaHooks::new(hooks.clone(), filters.clone())?.with_app(app.clone());
    lua_hooks.expose_runtime()?;

    // Lua dispatcher runs on a dedicated thread (mlua Lua state is not Send/Sync).
    // It loads modules, registers extensions, and executes provider handlers.
    let lua_dispatcher = LuaDispatcher::start(
        config.lua_modules_dir.clone(),
        hooks.clone(),
        filters.clone(),
        extensions.clone(),
    )?;
    app.register(lua_dispatcher.clone());

    tracing::info!("Extension registry summary (pre-runtime async load may race): {:?}", extensions.summary());

    let router = Router::new(app.clone(), db)
        .with_lua_dispatcher(lua_dispatcher)
        .with_filters(filters.clone());
    router.run().await?;

    Ok(())
}
