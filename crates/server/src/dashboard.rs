use actix_web::{HttpResponse, Responder};

/// Renders the 100% Rust-generated Vibe Dashboard SPA shell.
/// Screens are registered dynamically via `window.VibeDashboard.registerScreen(...)`.
pub async fn render_dashboard() -> impl Responder {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(DASHBOARD_HTML)
}

const DASHBOARD_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>Vibe Dashboard — Embroidery</title>
  <style>
    :root {
      --bg: #0b0e14;
      --panel: #131822;
      --panel-2: #1a2130;
      --border: #252f42;
      --text: #e6edf7;
      --muted: #8b9bb4;
      --accent: #7c5cff;
      --accent-2: #22d3ee;
      --danger: #f43f5e;
      --ok: #10b981;
    }
    * { box-sizing: border-box; }
    body {
      margin: 0;
      font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
      background: var(--bg);
      color: var(--text);
      height: 100vh;
      overflow: hidden;
    }
    .vibe-shell { display: grid; grid-template-columns: 240px 1fr; height: 100vh; }
    .vibe-sidebar {
      background: var(--panel);
      border-right: 1px solid var(--border);
      display: flex;
      flex-direction: column;
      padding: 18px 14px;
      gap: 16px;
      min-height: 0;
    }
    .vibe-brand {
      display: flex;
      align-items: center;
      gap: 10px;
      font-weight: 700;
      font-size: 16px;
      letter-spacing: -0.02em;
      padding: 4px 8px;
    }
    .vibe-brand-dot {
      width: 10px; height: 10px; border-radius: 50%;
      background: linear-gradient(135deg, var(--accent), var(--accent-2));
      box-shadow: 0 0 12px var(--accent);
    }
    .vibe-nav { display: flex; flex-direction: column; gap: 4px; flex: 1; overflow-y: auto; }
    .vibe-nav-item {
      display: flex; align-items: center; gap: 10px;
      padding: 10px 12px; border-radius: 8px;
      color: var(--muted); text-decoration: none; cursor: pointer;
      font-size: 14px; border: 1px solid transparent;
      transition: all .15s ease;
    }
    .vibe-nav-item:hover { background: var(--panel-2); color: var(--text); }
    .vibe-nav-item.active {
      background: rgba(124, 92, 255, 0.14);
      border-color: rgba(124, 92, 255, 0.35);
      color: var(--text);
    }
    .vibe-main { display: flex; flex-direction: column; overflow: hidden; min-height: 0; }
    .vibe-topbar {
      height: 58px;
      border-bottom: 1px solid var(--border);
      background: var(--panel);
      display: flex; align-items: center; justify-content: space-between;
      padding: 0 24px;
    }
    .vibe-user { display: flex; align-items: center; gap: 10px; font-size: 13px; }
    .vibe-badge {
      padding: 3px 8px; border-radius: 999px; font-size: 11px; font-weight: 600;
      text-transform: uppercase; background: rgba(34, 211, 238, 0.14); color: var(--accent-2);
      border: 1px solid rgba(34, 211, 238, 0.3);
    }
    .vibe-btn {
      background: var(--panel-2); color: var(--text); border: 1px solid var(--border);
      padding: 7px 12px; border-radius: 8px; cursor: pointer; font-size: 13px;
    }
    .vibe-btn.primary { background: var(--accent); border-color: var(--accent); color: #fff; font-weight: 600; }
    .vibe-view { flex: 1; overflow-y: auto; padding: 24px; }
    .vibe-card {
      background: var(--panel); border: 1px solid var(--border);
      border-radius: 12px; padding: 18px; margin-bottom: 16px;
    }
    .vibe-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 16px; }
    .vibe-login-wrap {
      display: flex; align-items: center; justify-content: center;
      height: 100vh; background: var(--bg);
    }
    .vibe-login-card { width: 380px; background: var(--panel); border: 1px solid var(--border); border-radius: 14px; padding: 24px; }
    .vibe-field { display: flex; flex-direction: column; gap: 6px; margin-bottom: 14px; }
    .vibe-field label { font-size: 12px; color: var(--muted); }
    .vibe-field input, .vibe-field select {
      background: var(--bg); border: 1px solid var(--border); color: var(--text);
      padding: 10px 12px; border-radius: 8px; font-size: 14px;
    }
    .vibe-error { color: var(--danger); font-size: 13px; margin-bottom: 10px; }
    .muted { color: var(--muted); font-size: 13px; }
  </style>
</head>
<body>
  <div id="vibe-root"></div>

  <script>
    (function () {
      const TOKEN_KEY = "vibe_paseto_token";
      const screens = [];
      let currentUser = null;

      function getToken() {
        return localStorage.getItem(TOKEN_KEY);
      }

      function setToken(token) {
        if (token) localStorage.setItem(TOKEN_KEY, token);
        else localStorage.removeItem(TOKEN_KEY);
      }

      async function api(path, options = {}) {
        const headers = Object.assign({ "Content-Type": "application/json" }, options.headers || {});
        const token = getToken();
        if (token) headers["Authorization"] = "Bearer " + token;
        const res = await fetch(path, Object.assign({}, options, { headers }));
        const data = await res.json().catch(() => ({}));
        if (!res.ok || data.success === false) {
          throw new Error(data.error || ("HTTP " + res.status));
        }
        return data.data !== undefined ? data.data : data;
      }

      function hasPermission(perm) {
        if (!perm) return true;
        if (!currentUser || !Array.isArray(currentUser.permissions)) return false;
        return currentUser.permissions.includes(perm);
      }

      function registerScreen(screen) {
        if (!screen || !screen.id || !screen.path || typeof screen.render !== "function") {
          throw new Error("registerScreen requires { id, path, render }");
        }
        const idx = screens.findIndex((s) => s.id === screen.id);
        if (idx >= 0) screens[idx] = screen;
        else screens.push(screen);
      }

      function getActiveScreen() {
        const pathname = window.location.pathname.replace(/^\/dashboard/, "") || "/";
        return screens.find((s) => s.path === pathname) || screens[0];
      }

      function navigate(path) {
        const target = path.startsWith("/dashboard") ? path : "/dashboard" + (path === "/" ? "" : path);
        window.history.pushState({}, "", target);
        renderApp();
      }

      function renderLogin(errorMsg) {
        const root = document.getElementById("vibe-root");
        root.innerHTML = `
          <div class="vibe-login-wrap">
            <form class="vibe-login-card" id="vibe-login-form">
              <div class="vibe-brand" style="padding:0;margin-bottom:16px;">
                <span class="vibe-brand-dot"></span>
                <span>Vibe Dashboard</span>
              </div>
              <p class="muted" style="margin-top:0;margin-bottom:18px;">Sign in with PASETO v4 + RBAC</p>
              ${errorMsg ? `<div class="vibe-error">${errorMsg}</div>` : ""}
              <div class="vibe-field">
                <label>Email</label>
                <input name="email" type="email" value="admin@embroidery.local" required />
              </div>
              <div class="vibe-field">
                <label>Password</label>
                <input name="password" type="password" value="password" required />
              </div>
              <div class="vibe-field">
                <label>Role (RBAC Demo)</label>
                <select name="role">
                  <option value="admin">Admin (Full Access)</option>
                  <option value="editor">Editor (Content + Media)</option>
                  <option value="author">Author (Posts + Media)</option>
                  <option value="viewer">Viewer (Read Only)</option>
                </select>
              </div>
              <button class="vibe-btn primary" type="submit" style="width:100%;">Sign In</button>
            </form>
          </div>
        `;
        document.getElementById("vibe-login-form").addEventListener("submit", async (e) => {
          e.preventDefault();
          const fd = new FormData(e.target);
          try {
            const data = await api("/api/auth/login", {
              method: "POST",
              body: JSON.stringify({
                email: fd.get("email"),
                password: fd.get("password"),
                role: fd.get("role"),
              }),
            });
            setToken(data.token);
            currentUser = data.user;
            renderApp();
          } catch (err) {
            renderLogin(err.message);
          }
        });
      }

      function renderApp() {
        if (!currentUser) return renderLogin();
        const allowedScreens = screens.filter((s) => hasPermission(s.permission));
        const active = getActiveScreen();
        const root = document.getElementById("vibe-root");

        root.innerHTML = `
          <div class="vibe-shell">
            <aside class="vibe-sidebar">
              <div class="vibe-brand">
                <span class="vibe-brand-dot"></span>
                <span>Vibe Dashboard</span>
              </div>
              <nav class="vibe-nav" id="vibe-nav"></nav>
              <a class="vibe-nav-item" href="/editor" target="_blank">Live Editor ↗</a>
            </aside>
            <div class="vibe-main">
              <header class="vibe-topbar">
                <div style="font-weight:600;">${active ? active.title : "Dashboard"}</div>
                <div class="vibe-user">
                  <span>${currentUser.email}</span>
                  <span class="vibe-badge">${currentUser.role}</span>
                  <button class="vibe-btn" id="vibe-logout">Logout</button>
                </div>
              </header>
              <main class="vibe-view" id="vibe-view"></main>
            </div>
          </div>
        `;

        const nav = document.getElementById("vibe-nav");
        allowedScreens.forEach((s) => {
          const item = document.createElement("a");
          item.className = "vibe-nav-item" + (active && active.id === s.id ? " active" : "");
          item.textContent = (s.icon ? s.icon + " " : "") + s.title;
          item.onclick = (e) => {
            e.preventDefault();
            navigate(s.path);
          };
          nav.appendChild(item);
        });

        document.getElementById("vibe-logout").onclick = () => {
          setToken(null);
          currentUser = null;
          renderLogin();
        };

        const view = document.getElementById("vibe-view");
        if (!active || !hasPermission(active.permission)) {
          view.innerHTML = `<div class="vibe-card"><h3>403 Forbidden</h3><p class="muted">Your role (${currentUser.role}) lacks permission to view this screen.</p></div>`;
          return;
        }
        active.render(view, { user: currentUser, api, hasPermission, navigate });
      }

      async function boot() {
        const token = getToken();
        if (token) {
          try {
            currentUser = await api("/api/auth/me");
          } catch (_) {
            setToken(null);
          }
        }
        renderApp();
      }

      window.addEventListener("popstate", renderApp);

      window.VibeDashboard = {
        registerScreen,
        navigate,
        api,
        hasPermission,
        getUser: () => currentUser,
      };

      // Built-in screens registered via the JS Screen Registry
      registerScreen({
        id: "overview",
        title: "Overview",
        icon: "◈",
        path: "/",
        permission: "dashboard:view",
        render(el, ctx) {
          el.innerHTML = `
            <div class="vibe-grid">
              <div class="vibe-card"><div class="muted">Auth</div><h3>PASETO v4.local</h3></div>
              <div class="vibe-card"><div class="muted">Active Role</div><h3>${ctx.user.role}</h3></div>
              <div class="vibe-card"><div class="muted">Registered Screens</div><h3>${screens.length}</h3></div>
            </div>
            <div class="vibe-card">
              <h3>JS Screen Registry</h3>
              <p class="muted">Register custom SPA screens from any JS bundle using <code>window.VibeDashboard.registerScreen({ id, title, path, permission, render })</code>.</p>
            </div>
          `;
        },
      });

      registerScreen({
        id: "pages",
        title: "Pages",
        icon: "▤",
        path: "/pages",
        permission: "pages:read",
        async render(el, ctx) {
          el.innerHTML = `<div class="vibe-card"><p class="muted">Loading pages...</p></div>`;
          try {
            const pages = await ctx.api("/api/pages");
            el.innerHTML = `<div class="vibe-card"><h3>Pages (${pages.length})</h3><pre class="muted">${JSON.stringify(pages, null, 2)}</pre></div>`;
          } catch (e) {
            el.innerHTML = `<div class="vibe-card"><p class="vibe-error">${e.message}</p></div>`;
          }
        },
      });

      registerScreen({
        id: "themes",
        title: "Themes (Lua + Luma)",
        icon: "✦",
        path: "/themes",
        permission: "themes:manage",
        render(el) {
          el.innerHTML = `<div class="vibe-card"><h3>Themes</h3><p class="muted">SSR powered by mlua + Luma template engine.</p></div>`;
        },
      });

      registerScreen({
        id: "modules",
        title: "Modules",
        icon: " puzzle",
        path: "/modules",
        permission: "dashboard:view",
        async render(el, ctx) {
          el.innerHTML = `<div class="vibe-card"><p class="muted">Loading modules...</p></div>`;
          try {
            const summary = await ctx.api("/api/extensions/summary");
            el.innerHTML = `<div class="vibe-card"><h3>Loaded Modules</h3><pre class="muted">${JSON.stringify(summary, null, 2)}</pre></div>`;
          } catch (e) {
            el.innerHTML = `<div class="vibe-card"><p class="vibe-error">${e.message}</p></div>`;
          }
        },
      });

      boot();
    })();
  </script>
</body>
</html>
"##;
