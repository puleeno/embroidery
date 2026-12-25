//! Dashboard module registry.
//!
//! Modules declare their dashboard contributions (menus, screens, widgets) in
//! their `<name>.module.json` manifest under the `dashboard` key. This registry
//! loads and validates those declarations, exposes one aggregated snapshot for
//! the SPA, and serves allow-listed module scripts for isolated execution.
//!
//! Patterns: Registry (contributions), Adapter (manifest -> normalized DTO),
//! Facade (single snapshot for the dashboard SPA).

use embroidery_core::error::AppError;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::sync::RwLock;
use tracing::{info, warn};

const MANIFEST_SUFFIX: &str = ".module.json";

/// Turns a Lua module stem like `shipping_flat` into a sidebar label.
fn humanize_module_id(id: &str) -> String {
    id.split(|c: char| c == '_' || c == '-' || c == '.')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn default_order() -> i32 {
    100
}

/// Dashboard section of a module manifest.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DashboardManifest {
    #[serde(default)]
    pub menus: Vec<MenuContribution>,
    #[serde(default)]
    pub screens: Vec<ScreenContribution>,
    #[serde(default)]
    pub widgets: Vec<WidgetContribution>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuContribution {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub icon: Option<String>,
    pub route: String,
    #[serde(default)]
    pub permission: Option<String>,
    #[serde(default)]
    pub section: Option<String>,
    #[serde(default = "default_order")]
    pub order: i32,
    /// Owning module id, set by the loader.
    #[serde(default)]
    pub module: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegionDef {
    pub id: String,
    #[serde(default)]
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenContribution {
    pub id: String,
    pub title: String,
    pub route: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub permission: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default = "default_order")]
    pub order: i32,
    /// Isolated JS file (relative to the modules dir) rendered for this screen.
    #[serde(default)]
    pub script: Option<String>,
    /// Handler name registered with `dashboard.register(id, fn)`.
    #[serde(default)]
    pub entry: Option<String>,
    /// Named regions for composite screens that host widgets from other modules.
    #[serde(default)]
    pub regions: Vec<RegionDef>,
    #[serde(default)]
    pub module: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetContribution {
    pub id: String,
    pub title: String,
    /// Target screen id (built-in or module-provided composite screen).
    pub screen: String,
    /// Target region id inside the screen.
    pub region: String,
    #[serde(default)]
    pub permission: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default = "default_order")]
    pub order: i32,
    #[serde(default)]
    pub script: Option<String>,
    #[serde(default)]
    pub entry: Option<String>,
    #[serde(default)]
    pub module: Option<String>,
}

/// Normalized dashboard contribution set of one module.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleDashboard {
    pub module: String,
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub scripts: Vec<String>,
    #[serde(default)]
    pub menus: Vec<MenuContribution>,
    #[serde(default)]
    pub screens: Vec<ScreenContribution>,
    #[serde(default)]
    pub widgets: Vec<WidgetContribution>,
}

/// Aggregated registry returned by `GET /api/dashboard/registry`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DashboardRegistrySnapshot {
    pub modules: Vec<ModuleDashboard>,
    pub menus: Vec<MenuContribution>,
    pub screens: Vec<ScreenContribution>,
    pub widgets: Vec<WidgetContribution>,
}

#[derive(Debug, Deserialize)]
struct RawModuleManifest {
    #[serde(default)]
    name: String,
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    dashboard: Option<DashboardManifest>,
}

pub struct DashboardRegistry {
    modules_dir: Option<PathBuf>,
    snapshot: RwLock<DashboardRegistrySnapshot>,
}

impl DashboardRegistry {
    /// Build a registry from the configured modules directory.
    pub fn load(modules_dir: Option<PathBuf>) -> Self {
        let registry = Self {
            modules_dir,
            snapshot: RwLock::new(DashboardRegistrySnapshot::default()),
        };
        if let Err(e) = registry.reload() {
            warn!("Dashboard registry load failed: {}", e);
        }
        registry
    }

    /// Rescan manifests from disk and replace the snapshot.
    pub fn reload(&self) -> Result<DashboardRegistrySnapshot, AppError> {
        let snapshot = self.scan()?;
        let mut guard = self
            .snapshot
            .write()
            .map_err(|_| AppError::internal("dashboard registry lock poisoned"))?;
        *guard = snapshot.clone();
        Ok(snapshot)
    }

    pub fn snapshot(&self) -> DashboardRegistrySnapshot {
        self.snapshot
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    /// Read a module script only when the manifest declared it (allow-list).
    pub fn read_script(&self, module_id: &str, file: &str) -> Result<String, AppError> {
        if !is_safe_script_name(file) {
            return Err(AppError::validation(format!("invalid script name: {}", file)));
        }
        let snapshot = self.snapshot();
        let module = snapshot
            .modules
            .iter()
            .find(|m| m.module == module_id)
            .ok_or_else(|| AppError::not_found(format!("module '{}' not found", module_id)))?;
        if !module.scripts.iter().any(|s| s == file) {
            return Err(AppError::not_found(format!(
                "script '{}' is not declared by module '{}'",
                file, module_id
            )));
        }
        let dir = self
            .modules_dir
            .as_ref()
            .ok_or_else(|| AppError::not_found("modules directory is not configured"))?;
        let dir_canon = std::fs::canonicalize(dir)?;
        let path_canon = std::fs::canonicalize(dir_canon.join(file))?;
        if !path_canon.starts_with(&dir_canon) {
            return Err(AppError::validation("script path escapes modules directory"));
        }
        Ok(std::fs::read_to_string(path_canon)?)
    }

    fn scan(&self) -> Result<DashboardRegistrySnapshot, AppError> {
        let Some(dir) = &self.modules_dir else {
            return Ok(DashboardRegistrySnapshot::default());
        };
        if !dir.exists() {
            warn!("Dashboard modules directory does not exist: {:?}", dir);
            return Ok(DashboardRegistrySnapshot::default());
        }

        let mut modules: BTreeMap<String, ModuleDashboard> = BTreeMap::new();
        let mut lua_stems: Vec<String> = Vec::new();

        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if !path.is_file() {
                continue;
            }
            let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if let Some(stem) = file_name.strip_suffix(MANIFEST_SUFFIX) {
                match read_manifest(&path) {
                    Ok(raw) => {
                        let module = build_module(stem, raw);
                        modules.insert(module.module.clone(), module);
                    }
                    Err(e) => warn!("Skipping dashboard manifest {}: {}", path.display(), e),
                }
            } else if path.extension().and_then(|e| e.to_str()) == Some("lua") {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    lua_stems.push(stem.to_string());
                }
            }
        }

        // Lua modules without a sidecar manifest still show up as module entries.
        for stem in lua_stems {
            modules
                .entry(stem.clone())
                .or_insert_with(|| ModuleDashboard {
                    module: stem.clone(),
                    name: stem,
                    version: "0.1.0".into(),
                    description: None,
                    scripts: Vec::new(),
                    menus: Vec::new(),
                    screens: Vec::new(),
                    widgets: Vec::new(),
                });
        }

        let mut menus = Vec::new();
        let mut screens = Vec::new();
        let mut widgets = Vec::new();
        let mut seen_menus = HashSet::new();
        let mut seen_screens = HashSet::new();
        let mut seen_widgets = HashSet::new();

        // Every Lua module is visible in the dashboard Modules section, even when
        // its manifest does not declare dedicated screens/widgets.
        for module in modules.values_mut() {
            if module.menus.is_empty() {
                let title = if module.name.is_empty() || module.name == module.module {
                    humanize_module_id(&module.module)
                } else {
                    module.name.clone()
                };
                module.menus.push(MenuContribution {
                    id: format!("modules.{}", module.module),
                    title,
                    icon: Some("◈".into()),
                    route: "/modules".into(),
                    permission: Some("dashboard:view".into()),
                    section: Some("Modules".into()),
                    order: 60,
                    module: Some(module.module.clone()),
                });
            }
        }

        for module in modules.values() {
            for menu in &module.menus {
                if seen_menus.insert(menu.id.clone()) {
                    menus.push(menu.clone());
                } else {
                    warn!("Duplicate dashboard menu id ignored: {}", menu.id);
                }
            }
            for screen in &module.screens {
                if seen_screens.insert(screen.id.clone()) {
                    screens.push(screen.clone());
                } else {
                    warn!("Duplicate dashboard screen id ignored: {}", screen.id);
                }
            }
            for widget in &module.widgets {
                if seen_widgets.insert(widget.id.clone()) {
                    widgets.push(widget.clone());
                } else {
                    warn!("Duplicate dashboard widget id ignored: {}", widget.id);
                }
            }
        }

        menus.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));
        screens.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));
        widgets.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));

        let snapshot = DashboardRegistrySnapshot {
            modules: modules.into_values().collect(),
            menus,
            screens,
            widgets,
        };
        info!(
            "Dashboard registry loaded {} module(s), {} screen(s), {} menu(s), {} widget(s)",
            snapshot.modules.len(),
            snapshot.screens.len(),
            snapshot.menus.len(),
            snapshot.widgets.len()
        );
        Ok(snapshot)
    }
}

fn read_manifest(path: &std::path::Path) -> Result<RawModuleManifest, AppError> {
    let content = std::fs::read_to_string(path)?;
    serde_json::from_str::<RawModuleManifest>(&content)
        .map_err(|e| AppError::validation(format!("invalid manifest JSON: {}", e)))
}

fn build_module(stem: &str, raw: RawModuleManifest) -> ModuleDashboard {
    let module_id = match normalize_id(&raw.name) {
        Some(id) => id,
        None => match normalize_id(stem) {
            Some(id) => id,
            None => stem.trim().to_lowercase().replace(' ', "-"),
        },
    };
    let version = raw
        .version
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| "0.1.0".into());
    let dashboard = raw.dashboard.unwrap_or_default();
    let mut scripts = Vec::new();

    let mut menus: Vec<MenuContribution> = dashboard
        .menus
        .into_iter()
        .filter_map(|m| normalize_menu(m, &module_id))
        .collect();

    let mut screens: Vec<ScreenContribution> = dashboard
        .screens
        .into_iter()
        .filter_map(|s| normalize_screen(s, &module_id, &mut scripts))
        .collect();

    let mut widgets: Vec<WidgetContribution> = dashboard
        .widgets
        .into_iter()
        .filter_map(|w| normalize_widget(w, &module_id, &mut scripts))
        .collect();

    menus.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));
    screens.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));
    widgets.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));

    ModuleDashboard {
        module: module_id.clone(),
        name: raw.name.trim().to_string().into_if_empty(&module_id),
        version,
        description: raw.description,
        scripts,
        menus,
        screens,
        widgets,
    }
}

/// Small helper to avoid an awkward `Option` dance for the display name.
trait IntoIfEmpty {
    fn into_if_empty(self, fallback: &str) -> String;
}

impl IntoIfEmpty for String {
    fn into_if_empty(self, fallback: &str) -> String {
        if self.trim().is_empty() {
            fallback.to_string()
        } else {
            self
        }
    }
}

fn normalize_id(raw: &str) -> Option<String> {
    let id = raw.trim().to_lowercase();
    if id.is_empty() {
        return None;
    }
    let valid = id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    valid.then_some(id)
}

fn normalize_route(raw: &str) -> Option<String> {
    let route = raw.trim().trim_end_matches('/');
    if !route.starts_with('/') {
        return None;
    }
    if route.contains("//") || route.contains("..") || route.contains(' ') {
        return None;
    }
    Some(route.to_string())
}

fn normalize_permission(raw: Option<String>) -> Option<String> {
    raw.map(|p| p.trim().to_string()).filter(|p| !p.is_empty())
}

/// Script files are flat names inside the modules dir (e.g. `catalog.dashboard.js`).
pub fn is_safe_script_name(name: &str) -> bool {
    let n = name.trim();
    !n.is_empty()
        && n.ends_with(".js")
        && !n.contains('/')
        && !n.contains('\\')
        && !n.contains("..")
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

fn normalize_menu(menu: MenuContribution, module_id: &str) -> Option<MenuContribution> {
    let id = normalize_id(&menu.id)?;
    let route = normalize_route(&menu.route)?;
    let title = menu.title.trim().to_string();
    if title.is_empty() {
        warn!("Dashboard menu '{}' in '{}' has no title; skipped", id, module_id);
        return None;
    }
    Some(MenuContribution {
        id,
        title,
        icon: menu.icon.map(|i| i.trim().to_string()).filter(|i| !i.is_empty()),
        route,
        permission: normalize_permission(menu.permission),
        section: menu
            .section
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        order: menu.order,
        module: Some(module_id.to_string()),
    })
}

fn normalize_screen(
    screen: ScreenContribution,
    module_id: &str,
    scripts: &mut Vec<String>,
) -> Option<ScreenContribution> {
    let id = normalize_id(&screen.id)?;
    let route = normalize_route(&screen.route)?;
    let title = screen.title.trim().to_string();
    if title.is_empty() {
        warn!("Dashboard screen '{}' in '{}' has no title; skipped", id, module_id);
        return None;
    }
    let script = match screen.script {
        Some(s) => {
            let s = s.trim().to_string();
            if !is_safe_script_name(&s) {
                warn!(
                    "Dashboard screen '{}' in '{}' has unsafe script name '{}'; skipped",
                    id, module_id, s
                );
                return None;
            }
            if !scripts.contains(&s) {
                scripts.push(s.clone());
            }
            Some(s)
        }
        None => None,
    };
    let regions: Vec<RegionDef> = screen
        .regions
        .into_iter()
        .filter_map(|r| {
            let rid = normalize_id(&r.id)?;
            Some(RegionDef {
                id: rid,
                title: r.title.map(|t| t.trim().to_string()).filter(|t| !t.is_empty()),
            })
        })
        .collect();
    if script.is_none() && regions.is_empty() {
        warn!(
            "Dashboard screen '{}' in '{}' needs a script or regions; skipped",
            id, module_id
        );
        return None;
    }
    let entry = screen
        .entry
        .map(|e| e.trim().to_string())
        .filter(|e| !e.is_empty())
        .or_else(|| Some(id.clone()));
    Some(ScreenContribution {
        id: id.clone(),
        title,
        route,
        icon: screen.icon.map(|i| i.trim().to_string()).filter(|i| !i.is_empty()),
        permission: normalize_permission(screen.permission),
        description: screen
            .description
            .map(|d| d.trim().to_string())
            .filter(|d| !d.is_empty()),
        order: screen.order,
        script,
        entry,
        regions,
        module: Some(module_id.to_string()),
    })
}

fn normalize_widget(
    widget: WidgetContribution,
    module_id: &str,
    scripts: &mut Vec<String>,
) -> Option<WidgetContribution> {
    let id = normalize_id(&widget.id)?;
    let screen = normalize_id(&widget.screen)?;
    let region = normalize_id(&widget.region)?;
    let title = widget.title.trim().to_string();
    if title.is_empty() {
        warn!("Dashboard widget '{}' in '{}' has no title; skipped", id, module_id);
        return None;
    }
    let script = match widget.script {
        Some(s) => {
            let s = s.trim().to_string();
            if !is_safe_script_name(&s) {
                warn!(
                    "Dashboard widget '{}' in '{}' has unsafe script name '{}'; skipped",
                    id, module_id, s
                );
                return None;
            }
            if !scripts.contains(&s) {
                scripts.push(s.clone());
            }
            Some(s)
        }
        None => None,
    };
    if script.is_none() {
        warn!("Dashboard widget '{}' in '{}' has no script; skipped", id, module_id);
        return None;
    }
    let entry = widget
        .entry
        .map(|e| e.trim().to_string())
        .filter(|e| !e.is_empty())
        .or_else(|| Some(id.clone()));
    Some(WidgetContribution {
        id,
        title,
        screen,
        region,
        permission: normalize_permission(widget.permission),
        description: widget
            .description
            .map(|d| d.trim().to_string())
            .filter(|d| !d.is_empty()),
        order: widget.order,
        script,
        entry,
        module: Some(module_id.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_and_script_validation() {
        assert_eq!(normalize_route("/catalog/"), Some("/catalog".into()));
        assert_eq!(normalize_route("catalog"), None);
        assert_eq!(normalize_route("/../etc"), None);
        assert!(is_safe_script_name("catalog.dashboard.js"));
        assert!(!is_safe_script_name("../catalog.js"));
        assert!(!is_safe_script_name("catalog.lua"));
    }

    #[test]
    fn build_module_normalizes_contributions() {
        let raw = RawModuleManifest {
            name: "Catalog".into(),
            version: Some("1.2.3".into()),
            description: Some("demo".into()),
            dashboard: Some(DashboardManifest {
                menus: vec![MenuContribution {
                    id: "Catalog".into(),
                    title: "Catalog".into(),
                    icon: None,
                    route: "/catalog/".into(),
                    permission: Some("dashboard:view".into()),
                    section: None,
                    order: 40,
                    module: None,
                }],
                screens: vec![ScreenContribution {
                    id: "catalog.products".into(),
                    title: "Products".into(),
                    route: "/catalog".into(),
                    icon: None,
                    permission: None,
                    description: None,
                    order: 40,
                    script: Some("catalog.dashboard.js".into()),
                    entry: None,
                    regions: vec![],
                    module: None,
                }],
                widgets: vec![WidgetContribution {
                    id: "catalog.overview".into(),
                    title: "Catalog".into(),
                    screen: "overview".into(),
                    region: "main".into(),
                    permission: None,
                    description: None,
                    order: 10,
                    script: Some("catalog.dashboard.js".into()),
                    entry: None,
                    module: None,
                }],
            }),
        };
        let module = build_module("catalog", raw);
        assert_eq!(module.module, "catalog");
        assert_eq!(module.scripts, vec!["catalog.dashboard.js".to_string()]);
        assert_eq!(module.menus[0].route, "/catalog");
        assert_eq!(module.screens[0].entry.as_deref(), Some("catalog.products"));
        assert_eq!(module.widgets[0].module.as_deref(), Some("catalog"));
    }
}
