use crate::runtime::LuaModuleRuntime;
use embroidery_core::error::AppError;
use embroidery_core::extensions::ExtensionRegistry;
use embroidery_core::hooks::{FilterRegistry, HookRegistry};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{mpsc, oneshot};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DispatchRequest {
    pub kind: String,
    pub provider_id: String,
    pub action: String,
    #[serde(default)]
    pub payload: JsonValue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DispatchResponse {
    pub ok: bool,
    pub kind: String,
    pub provider_id: String,
    pub action: String,
    pub module: Option<String>,
    pub handler: Option<String>,
    pub result: Option<JsonValue>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalRequest {
    pub code: String,
    #[serde(default = "default_script_name")]
    pub name: String,
}

fn default_script_name() -> String {
    "dynamic.lua".into()
}

enum DispatcherCommand {
    Dispatch {
        req: DispatchRequest,
        respond_to: oneshot::Sender<Result<DispatchResponse, AppError>>,
    },
    Eval {
        req: EvalRequest,
        respond_to: oneshot::Sender<Result<JsonValue, AppError>>,
    },
    Reload {
        respond_to: oneshot::Sender<Result<JsonValue, AppError>>,
    },
    OopSummary {
        respond_to: oneshot::Sender<Result<JsonValue, AppError>>,
    },
    RunHook {
        name: String,
        payload: JsonValue,
        is_filter: bool,
        respond_to: oneshot::Sender<Result<JsonValue, AppError>>,
    },
    ApplyFilter {
        name: Arc<str>,
        value: JsonValue,
        ctx: JsonValue,
        ids: Vec<Arc<str>>,
        respond_to: oneshot::Sender<Result<JsonValue, AppError>>,
    },
    Summary {
        respond_to: oneshot::Sender<JsonValue>,
    },
    ListModules {
        respond_to: oneshot::Sender<JsonValue>,
    },
}

/// Thread-backed dispatcher for Lua OOP modules and provider handlers.
///
/// mlua (LuaJIT) runtime is kept on a dedicated thread to avoid Send/Sync issues.
#[derive(Clone)]
pub struct LuaDispatcher {
    tx: mpsc::Sender<DispatcherCommand>,
}

impl LuaDispatcher {
    pub fn start(
        modules_dir: Option<PathBuf>,
        hooks: Arc<HookRegistry>,
        filters: Arc<FilterRegistry>,
        extensions: Arc<ExtensionRegistry>,
    ) -> Result<Self, AppError> {
        let (tx, mut rx) = mpsc::channel::<DispatcherCommand>(64);

        std::thread::Builder::new()
            .name("lua-dispatcher".into())
            .spawn(move || {
                let runtime = match LuaModuleRuntime::new(hooks, filters, extensions.clone()) {
                    Ok(r) => r,
                    Err(e) => {
                        tracing::error!("Failed to initialize LuaModuleRuntime: {}", e);
                        return;
                    }
                };

                if let Some(dir) = &modules_dir {
                    if dir.exists() {
                        match runtime.load_modules_from_dir(dir) {
                            Ok(count) => tracing::info!("LuaDispatcher loaded {} module(s) from {:?}", count, dir),
                            Err(e) => tracing::error!("LuaDispatcher failed to load modules from {:?}: {}", dir, e),
                        }
                    } else {
                        tracing::warn!("LuaDispatcher modules dir does not exist: {:?}", dir);
                    }
                }

                while let Some(cmd) = rx.blocking_recv() {
                    match cmd {
                        DispatcherCommand::Dispatch { req, respond_to } => {
                            let result = runtime.dispatch_provider(&req.kind, &req.provider_id, &req.action, req.payload.clone())
                                .map(|(module, handler, value)| DispatchResponse {
                                    ok: true,
                                    kind: req.kind.clone(),
                                    provider_id: req.provider_id.clone(),
                                    action: req.action.clone(),
                                    module: Some(module),
                                    handler: Some(handler),
                                    result: Some(value),
                                    error: None,
                                })
                                .or_else(|e| Ok(DispatchResponse {
                                    ok: false,
                                    kind: req.kind.clone(),
                                    provider_id: req.provider_id.clone(),
                                    action: req.action.clone(),
                                    module: None,
                                    handler: None,
                                    result: None,
                                    error: Some(e.to_string()),
                                }));
                            let _ = respond_to.send(result);
                        }
                        DispatcherCommand::Eval { req, respond_to } => {
                            let _ = respond_to.send(runtime.eval_code(&req.code, &req.name));
                        }
                        DispatcherCommand::Reload { respond_to } => {
                            let result = match &modules_dir {
                                Some(dir) => runtime.reload_modules_from_dir(dir).map(|count| {
                                    serde_json::json!({ "reloaded": count, "dir": dir.to_string_lossy() })
                                }),
                                None => Ok(serde_json::json!({ "reloaded": 0, "dir": null })),
                            };
                            let _ = respond_to.send(result);
                        }
                        DispatcherCommand::OopSummary { respond_to } => {
                            let _ = respond_to.send(runtime.oop_summary());
                        }
                        DispatcherCommand::RunHook { name, payload, is_filter, respond_to } => {
                            let result = if is_filter {
                                runtime.run_lua_filter(&name, payload)
                            } else {
                                runtime.run_lua_hook(&name, payload)
                            };
                            let _ = respond_to.send(result);
                        }
                        DispatcherCommand::ApplyFilter { name, value, ctx, ids, respond_to } => {
                            let result = runtime.run_lua_filter_group(&name, value, ctx, &ids);
                            let _ = respond_to.send(result);
                        }
                        DispatcherCommand::Summary { respond_to } => {
                            let oop = runtime.oop_summary().unwrap_or(serde_json::json!({}));
                            let summary = serde_json::json!({
                                "extensions": extensions.summary(),
                                "modules": extensions.list_modules(),
                                "post_types": extensions.list_post_types(),
                                "providers": {
                                    "payment_gateways": extensions.list_payment_gateways(),
                                    "shipping_providers": extensions.list_shipping_providers(),
                                    "tax_calculators": extensions.list_tax_calculators(),
                                    "billing_providers": extensions.list_billing_providers(),
                                    "invoice_providers": extensions.list_invoice_providers(),
                                    "tax_declaration_providers": extensions.list_tax_declaration_providers(),
                                    "sales_modules": extensions.list_custom_extensions("sales"),
                                },
                                "oop": oop,
                            });
                            let _ = respond_to.send(summary);
                        }
                        DispatcherCommand::ListModules { respond_to } => {
                            let mods = serde_json::json!({ "modules": extensions.list_modules() });
                            let _ = respond_to.send(mods);
                        }
                    }
                }
            })
            .map_err(|e| AppError::internal(format!("failed to spawn lua dispatcher thread: {}", e)))?;

        Ok(Self { tx })
    }

    pub async fn dispatch(&self, req: DispatchRequest) -> Result<DispatchResponse, AppError> {
        let (respond_to, rx) = oneshot::channel();
        self.tx
            .send(DispatcherCommand::Dispatch { req, respond_to })
            .await
            .map_err(|_| AppError::internal("lua dispatcher channel closed"))?;
        rx.await
            .map_err(|_| AppError::internal("lua dispatcher response dropped"))?
    }

    pub async fn eval(&self, req: EvalRequest) -> Result<JsonValue, AppError> {
        let (respond_to, rx) = oneshot::channel();
        self.tx
            .send(DispatcherCommand::Eval { req, respond_to })
            .await
            .map_err(|_| AppError::internal("lua dispatcher channel closed"))?;
        rx.await
            .map_err(|_| AppError::internal("lua dispatcher response dropped"))?
    }

    pub async fn reload(&self) -> Result<JsonValue, AppError> {
        let (respond_to, rx) = oneshot::channel();
        self.tx
            .send(DispatcherCommand::Reload { respond_to })
            .await
            .map_err(|_| AppError::internal("lua dispatcher channel closed"))?;
        rx.await
            .map_err(|_| AppError::internal("lua dispatcher response dropped"))?
    }

    pub async fn oop_summary(&self) -> Result<JsonValue, AppError> {
        let (respond_to, rx) = oneshot::channel();
        self.tx
            .send(DispatcherCommand::OopSummary { respond_to })
            .await
            .map_err(|_| AppError::internal("lua dispatcher channel closed"))?;
        rx.await
            .map_err(|_| AppError::internal("lua dispatcher response dropped"))?
    }

    pub async fn run_hook(
        &self,
        name: String,
        payload: JsonValue,
        is_filter: bool,
    ) -> Result<JsonValue, AppError> {
        let (respond_to, rx) = oneshot::channel();
        self.tx
            .send(DispatcherCommand::RunHook {
                name,
                payload,
                is_filter,
                respond_to,
            })
            .await
            .map_err(|_| AppError::internal("lua dispatcher channel closed"))?;
        rx.await
            .map_err(|_| AppError::internal("lua dispatcher response dropped"))?
    }

    /// Applies only the selected Lua filter ids for one hook point in plan order.
    pub async fn apply_filter(
        &self,
        name: Arc<str>,
        value: JsonValue,
        ctx: JsonValue,
        ids: Vec<Arc<str>>,
    ) -> Result<JsonValue, AppError> {
        let (respond_to, rx) = oneshot::channel();
        self.tx
            .send(DispatcherCommand::ApplyFilter {
                name,
                value,
                ctx,
                ids,
                respond_to,
            })
            .await
            .map_err(|_| AppError::internal("lua dispatcher channel closed"))?;
        rx.await
            .map_err(|_| AppError::internal("lua dispatcher response dropped"))?
    }

    pub async fn summary(&self) -> Result<JsonValue, AppError> {
        let (respond_to, rx) = oneshot::channel();
        self.tx
            .send(DispatcherCommand::Summary { respond_to })
            .await
            .map_err(|_| AppError::internal("lua dispatcher channel closed"))?;
        rx.await
            .map_err(|_| AppError::internal("lua dispatcher response dropped"))
    }

    pub async fn list_modules(&self) -> Result<JsonValue, AppError> {
        let (respond_to, rx) = oneshot::channel();
        self.tx
            .send(DispatcherCommand::ListModules { respond_to })
            .await
            .map_err(|_| AppError::internal("lua dispatcher channel closed"))?;
        rx.await
            .map_err(|_| AppError::internal("lua dispatcher response dropped"))
    }
}
