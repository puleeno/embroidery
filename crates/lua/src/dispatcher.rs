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

enum DispatcherCommand {
    Dispatch {
        req: DispatchRequest,
        respond_to: oneshot::Sender<Result<DispatchResponse, AppError>>,
    },
    Summary {
        respond_to: oneshot::Sender<JsonValue>,
    },
    ListModules {
        respond_to: oneshot::Sender<JsonValue>,
    },
}

/// Thread-backed dispatcher for Lua provider handlers.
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

                if let Some(dir) = modules_dir {
                    if dir.exists() {
                        match runtime.load_modules_from_dir(&dir) {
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
                        DispatcherCommand::Summary { respond_to } => {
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
                                }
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
