use actix_web::{dev::Payload, web, FromRequest, HttpRequest, HttpResponse, Responder};
use chrono::{Duration, Utc};
use embroidery_core::error::AppError;
use pasetors::claims::{Claims as PasetoClaims, ClaimsValidationRules};
use pasetors::keys::{Generate, SymmetricKey};
use pasetors::token::UntrustedToken;
use pasetors::{local, version4::V4, Local};
use serde::{Deserialize, Serialize};
use std::future::{ready, Ready};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Admin,
    Editor,
    Author,
    Viewer,
}

impl Role {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "admin" => Role::Admin,
            "editor" => Role::Editor,
            "author" => Role::Author,
            _ => Role::Viewer,
        }
    }

    pub fn permissions(&self) -> &'static [&'static str] {
        match self {
            Role::Admin => &[
                "dashboard:view",
                "pages:read",
                "pages:write",
                "posts:read",
                "posts:write",
                "media:read",
                "media:write",
                "themes:manage",
                "users:manage",
            ],
            Role::Editor => &[
                "dashboard:view",
                "pages:read",
                "pages:write",
                "posts:read",
                "posts:write",
                "media:read",
                "media:write",
            ],
            Role::Author => &[
                "dashboard:view",
                "posts:read",
                "posts:write",
                "media:read",
                "media:write",
            ],
            Role::Viewer => &["dashboard:view", "pages:read", "posts:read", "media:read"],
        }
    }

    pub fn has_permission(&self, perm: &str) -> bool {
        self.permissions().contains(&perm)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthClaims {
    pub sub: String,
    pub email: String,
    pub role: Role,
    pub permissions: Vec<String>,
}

pub struct PasetoAuth {
    key: SymmetricKey<V4>,
}

impl PasetoAuth {
    pub fn new_from_env() -> Self {
        let key = if let Ok(secret) = std::env::var("PASETO_KEY") {
            let bytes = secret.as_bytes();
            let mut buf = [0u8; 32];
            let len = bytes.len().min(32);
            buf[..len].copy_from_slice(&bytes[..len]);
            SymmetricKey::<V4>::from(&buf).unwrap_or_else(|_| SymmetricKey::<V4>::generate().unwrap())
        } else {
            // Stable development signing key so restarts do not invalidate browser sessions.
            // Set PASETO_KEY in production.
            tracing::warn!("PASETO_KEY not set; using fixed development key");
            SymmetricKey::<V4>::from(
                b"embroidery-dev-paseto-key-32byte",
            )
            .expect("Failed to create development PASETO v4 key")
        };
        Self { key }
    }

    pub fn issue_token(&self, user_id: &str, email: &str, role: Role) -> Result<String, AppError> {
        let mut claims = PasetoClaims::new()
            .map_err(|e| AppError::Internal(format!("PASETO claims error: {}", e)))?;
        let exp = (Utc::now() + Duration::hours(24)).to_rfc3339();
        claims
            .expiration(&exp)
            .map_err(|e| AppError::Internal(format!("PASETO exp error: {}", e)))?;
        claims
            .subject(user_id)
            .map_err(|e| AppError::Internal(format!("PASETO sub error: {}", e)))?;
        claims
            .add_additional("email", email)
            .map_err(|e| AppError::Internal(format!("PASETO email error: {}", e)))?;
        claims
            .add_additional("role", serde_json::to_value(role).unwrap())
            .map_err(|e| AppError::Internal(format!("PASETO role error: {}", e)))?;

        local::encrypt(&self.key, &claims, None, None)
            .map_err(|e| AppError::Internal(format!("PASETO encrypt error: {}", e)))
    }

    pub fn verify_token(&self, token: &str) -> Result<AuthClaims, AppError> {
        let rules = ClaimsValidationRules::new();
        let untrusted = UntrustedToken::<Local, V4>::try_from(token)
            .map_err(|e| AppError::validation(format!("Invalid PASETO token: {}", e)))?;
        let trusted = local::decrypt(&self.key, &untrusted, &rules, None, None)
            .map_err(|e| AppError::validation(format!("PASETO verification failed: {}", e)))?;

        let payload = trusted
            .payload_claims()
            .ok_or_else(|| AppError::validation("Missing PASETO claims"))?;

        let sub = payload
            .get_claim("sub")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let email = payload
            .get_claim("email")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let role_str = payload
            .get_claim("role")
            .and_then(|v| v.as_str())
            .unwrap_or("viewer");
        let role = Role::from_str(role_str);
        let permissions = role.permissions().iter().map(|s| s.to_string()).collect();

        Ok(AuthClaims {
            sub,
            email,
            role,
            permissions,
        })
    }
}

/// Actix extractor that validates `Authorization: Bearer <paseto_token>`.
pub struct AuthenticatedUser(pub AuthClaims);

impl FromRequest for AuthenticatedUser {
    type Error = actix_web::Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let auth = match req.app_data::<web::Data<Arc<PasetoAuth>>>() {
            Some(a) => a,
            None => {
                return ready(Err(actix_web::error::ErrorInternalServerError(
                    "PasetoAuth not configured",
                )))
            }
        };

        let header = req
            .headers()
            .get("Authorization")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("");

        let token = match header.strip_prefix("Bearer ") {
            Some(t) => t.trim(),
            None => {
                return ready(Err(actix_web::error::ErrorUnauthorized(
                    "Missing Bearer PASETO token",
                )))
            }
        };

        match auth.verify_token(token) {
            Ok(claims) => ready(Ok(AuthenticatedUser(claims))),
            Err(e) => ready(Err(actix_web::error::ErrorUnauthorized(e.to_string()))),
        }
    }
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
    pub role: Option<String>,
}

pub async fn login(
    auth: web::Data<Arc<PasetoAuth>>,
    body: web::Json<LoginRequest>,
) -> impl Responder {
    if body.email.trim().is_empty() || body.password.trim().is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "error": "Email and password are required"
        }));
    }

    let role = body
        .role
        .as_deref()
        .map(Role::from_str)
        .unwrap_or(Role::Admin);

    match auth.issue_token(&body.email, &body.email, role) {
        Ok(token) => HttpResponse::Ok().json(serde_json::json!({
            "success": true,
            "data": {
                "token": token,
                "user": {
                    "email": body.email,
                    "role": role,
                    "permissions": role.permissions()
                }
            }
        })),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "success": false,
            "error": e.to_string()
        })),
    }
}

pub async fn me(user: AuthenticatedUser) -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": user.0
    }))
}
