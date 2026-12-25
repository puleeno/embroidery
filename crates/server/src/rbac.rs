//! Role-based access control (RBAC) policy.
//!
//! Layered design:
//! - `PermissionDef` / `permission_catalog()`: single source of truth for permission ids.
//! - `Role`: default roles with hierarchy levels and permission sets.
//! - `Role::has_permission` / `Role::can_manage`: policy evaluation (pure, no I/O).
//! - `require_permission` / `require_root`: HTTP guards used by route handlers.
//!
//! Default roles (highest to lowest): root, admin, manager, editor, user, guest.
//! `root` is reserved for owners / technicians and bypasses every permission check.

use actix_web::HttpResponse;
use serde::{Deserialize, Serialize};

use crate::auth::AuthClaims;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Root,
    Admin,
    Manager,
    Editor,
    User,
    Guest,
}

/// Permission metadata shown in API responses and the dashboard.
#[derive(Debug, Clone, Serialize)]
pub struct PermissionDef {
    pub id: &'static str,
    pub label: &'static str,
    pub root_only: bool,
}

const PERMISSIONS: &[PermissionDef] = &[
    PermissionDef { id: "content:read", label: "Read public content", root_only: false },
    PermissionDef { id: "profile:read", label: "View own profile", root_only: false },
    PermissionDef { id: "profile:write", label: "Edit own profile", root_only: false },
    PermissionDef { id: "dashboard:view", label: "Open dashboard", root_only: false },
    PermissionDef { id: "pages:read", label: "View pages", root_only: false },
    PermissionDef { id: "pages:write", label: "Create and edit pages", root_only: false },
    PermissionDef { id: "pages:delete", label: "Delete pages", root_only: false },
    PermissionDef { id: "posts:read", label: "View posts", root_only: false },
    PermissionDef { id: "posts:write", label: "Create and edit posts", root_only: false },
    PermissionDef { id: "posts:delete", label: "Delete posts", root_only: false },
    PermissionDef { id: "media:read", label: "View media", root_only: false },
    PermissionDef { id: "media:write", label: "Upload and edit media", root_only: false },
    PermissionDef { id: "media:delete", label: "Delete media", root_only: false },
    PermissionDef { id: "users:read", label: "View users", root_only: false },
    PermissionDef { id: "users:manage", label: "Create, edit and delete users", root_only: false },
    PermissionDef { id: "themes:manage", label: "Manage themes and site chrome", root_only: false },
    PermissionDef { id: "modules:manage", label: "View and manage modules", root_only: false },
    PermissionDef { id: "settings:manage", label: "Manage settings", root_only: false },
    PermissionDef { id: "ai:use", label: "Use AI assistant and tools", root_only: false },
    PermissionDef { id: "roles:manage", label: "Manage roles and access", root_only: true },
    PermissionDef { id: "system:manage", label: "Run system and runtime actions", root_only: true },
];

/// Full permission catalog.
pub fn permission_catalog() -> &'static [PermissionDef] {
    PERMISSIONS
}

/// Role hierarchy and permission sets.
///
/// Permissions are cumulative upward: each role inherits every permission of
/// the role directly below it and adds its own.
impl Role {
    pub const ALL: [Role; 6] = [
        Role::Root,
        Role::Admin,
        Role::Manager,
        Role::Editor,
        Role::User,
        Role::Guest,
    ];

    pub fn from_str(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "root" => Role::Root,
            "admin" => Role::Admin,
            "manager" => Role::Manager,
            "editor" => Role::Editor,
            "user" => Role::User,
            "guest" | "viewer" => Role::Guest,
            "author" => Role::Editor,
            _ => Role::Guest,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Role::Root => "root",
            Role::Admin => "admin",
            Role::Manager => "manager",
            Role::Editor => "editor",
            Role::User => "user",
            Role::Guest => "guest",
        }
    }

    /// Higher level means more authority. Used to decide who may manage whom.
    pub fn level(&self) -> u8 {
        match self {
            Role::Root => 100,
            Role::Admin => 80,
            Role::Manager => 60,
            Role::Editor => 40,
            Role::User => 20,
            Role::Guest => 10,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Role::Root => "Root",
            Role::Admin => "Administrator",
            Role::Manager => "Manager",
            Role::Editor => "Editor",
            Role::User => "User",
            Role::Guest => "Guest",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Role::Root => "Owner / technician. Full access, including system and role management.",
            Role::Admin => "Runs the store: users, themes, modules, settings and all content.",
            Role::Manager => "Manages content, media and team overview, including deletion.",
            Role::Editor => "Creates and edits pages, posts and media.",
            Role::User => "Registered customer account with a profile.",
            Role::Guest => "Public visitor. Read-only access to public content.",
        }
    }

    pub fn is_root(&self) -> bool {
        matches!(self, Role::Root)
    }

    /// Root is only assignable to owner / technician accounts.
    pub fn root_only(&self) -> bool {
        self.is_root()
    }

    /// Permissions own to a single role, before inheritance.
    fn own_permissions(&self) -> &'static [&'static str] {
        match self {
            Role::Root => &["roles:manage", "system:manage"],
            Role::Admin => &[
                "users:manage",
                "themes:manage",
                "modules:manage",
                "settings:manage",
            ],
            Role::Manager => &["pages:delete", "posts:delete", "media:delete", "users:read"],
            Role::Editor => &[
                "dashboard:view",
                "ai:use",
                "pages:read",
                "pages:write",
                "posts:read",
                "posts:write",
                "media:read",
                "media:write",
            ],
            Role::User => &["profile:read", "profile:write"],
            Role::Guest => &["content:read"],
        }
    }

    fn lower(&self) -> Option<Role> {
        match self {
            Role::Root => Some(Role::Admin),
            Role::Admin => Some(Role::Manager),
            Role::Manager => Some(Role::Editor),
            Role::Editor => Some(Role::User),
            Role::User => Some(Role::Guest),
            Role::Guest => None,
        }
    }

    /// Effective permission list: this role's permissions plus all inherited ones.
    pub fn permissions(&self) -> Vec<&'static str> {
        let mut out: Vec<&'static str> = Vec::new();
        let mut current = Some(*self);
        while let Some(role) = current {
            for perm in role.own_permissions() {
                if !out.contains(perm) {
                    out.push(perm);
                }
            }
            current = role.lower();
        }
        out
    }

    /// Root passes every check; other roles use their effective permission list.
    pub fn has_permission(&self, perm: &str) -> bool {
        if self.is_root() {
            return true;
        }
        self.permissions().contains(&perm)
    }

    /// True when this role has strictly more authority than `other`.
    pub fn can_manage(&self, other: Role) -> bool {
        self.level() > other.level()
    }
}

/// Emails allowed to sign in with the root role. Configure with
/// `RBAC_ROOT_EMAILS` (comma separated). Defaults are owner / technician demo accounts.
pub fn root_login_emails() -> Vec<String> {
    match std::env::var("RBAC_ROOT_EMAILS") {
        Ok(raw) if !raw.trim().is_empty() => raw
            .split(',')
            .map(|e| e.trim().to_lowercase())
            .filter(|e| !e.is_empty())
            .collect(),
        _ => vec![
            "owner@embroidery.local".to_string(),
            "root@embroidery.local".to_string(),
            "technician@embroidery.local".to_string(),
        ],
    }
}

pub fn is_root_login_allowed(email: &str) -> bool {
    let email = email.trim().to_lowercase();
    root_login_emails().iter().any(|allowed| allowed == &email)
}

fn forbidden(message: String) -> HttpResponse {
    HttpResponse::Forbidden().json(serde_json::json!({
        "success": false,
        "data": null,
        "error": message
    }))
}

/// Route guard: caller must hold `permission`.
pub fn require_permission(user: &AuthClaims, permission: &str) -> Result<(), HttpResponse> {
    if user.role.has_permission(permission) {
        Ok(())
    } else {
        Err(forbidden(format!(
            "Permission '{}' is required (role: {})",
            permission,
            user.role.as_str()
        )))
    }
}

/// Route guard: caller must be root (owner / technician).
pub fn require_root(user: &AuthClaims) -> Result<(), HttpResponse> {
    if user.role.is_root() {
        Ok(())
    } else {
        Err(forbidden(format!(
            "Root role is required (role: {})",
            user.role.as_str()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_hierarchy_and_permissions() {
        assert_eq!(Role::from_str("ROOT"), Role::Root);
        assert_eq!(Role::from_str("unknown"), Role::Guest);
        assert!(Role::Root.has_permission("anything:at-all"));
        assert!(Role::Admin.has_permission("pages:write"));
        assert!(Role::Manager.has_permission("media:delete"));
        assert!(!Role::Manager.has_permission("system:manage"));
        assert!(!Role::Editor.has_permission("pages:delete"));
        assert!(!Role::Editor.has_permission("dashboard:view") == false);
        assert!(Role::User.has_permission("profile:write"));
        assert!(!Role::User.has_permission("dashboard:view"));
        assert!(!Role::Guest.has_permission("profile:read"));
        assert!(Role::Admin.can_manage(Role::Manager));
        assert!(!Role::Editor.can_manage(Role::Manager));
        assert!(Role::Root.can_manage(Role::Admin));
    }
}
