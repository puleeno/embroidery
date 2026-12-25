import { escapeHtml } from './dom.js';

/** Owns DOM for login, application chrome (sidebar/topbar/view) and toasts. */
export class Shell {
  constructor({ root, onLogin, onLogout }) {
    this.root = root;
    this.onLogin = onLogin;
    this.onLogout = onLogout;
    this.toastHost = document.getElementById('vibe-toasts');
    this.refs = {};
  }

  renderLogin(errorMessage = '') {
    this.refs = {};
    this.root.innerHTML = `
      <div class="vibe-login-wrap">
        <form class="vibe-login-card" id="vibe-login-form">
          <div class="vibe-brand" style="padding:0;margin-bottom:16px;">
            <span class="vibe-brand-dot"></span>
            <span>Vibe Dashboard</span>
          </div>
          <p class="muted" style="margin-top:0;margin-bottom:18px;">Sign in with PASETO v4 + RBAC</p>
          ${errorMessage ? `<div class="vibe-error" style="margin-bottom:10px;">${escapeHtml(errorMessage)}</div>` : ''}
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

    const form = this.root.querySelector('#vibe-login-form');
    form.addEventListener('submit', async (event) => {
      event.preventDefault();
      const data = new FormData(form);
      const submit = form.querySelector('button[type="submit"]');
      submit.disabled = true;
      try {
        await this.onLogin({
          email: data.get('email'),
          password: data.get('password'),
          role: data.get('role'),
        });
      } catch (error) {
        this.renderLogin(error && error.message ? error.message : 'Sign in failed');
      }
    });
  }

  renderLayout() {
    this.root.innerHTML = `
      <div class="vibe-shell">
        <aside class="vibe-sidebar">
          <div class="vibe-brand">
            <span class="vibe-brand-dot"></span>
            <span>Vibe Dashboard</span>
          </div>
          <nav class="vibe-nav" id="vibe-nav"></nav>
          <a class="vibe-nav-item vibe-footer-link" href="/editor" target="_blank" rel="noopener">Live Editor ↗</a>
        </aside>
        <div class="vibe-main">
          <header class="vibe-topbar">
            <div class="vibe-topbar-title" id="vibe-title">Dashboard</div>
            <div class="vibe-user">
              <span id="vibe-user-email"></span>
              <span class="vibe-badge" id="vibe-user-role"></span>
              <button class="vibe-btn" id="vibe-logout">Logout</button>
            </div>
          </header>
          <main class="vibe-view" id="vibe-view"></main>
        </div>
      </div>
    `;

    this.refs = {
      nav: this.root.querySelector('#vibe-nav'),
      title: this.root.querySelector('#vibe-title'),
      email: this.root.querySelector('#vibe-user-email'),
      role: this.root.querySelector('#vibe-user-role'),
      view: this.root.querySelector('#vibe-view'),
      logout: this.root.querySelector('#vibe-logout'),
    };
    this.refs.logout.addEventListener('click', () => this.onLogout());
  }

  get view() {
    return this.refs.view || null;
  }

  setTitle(title) {
    if (this.refs.title) this.refs.title.textContent = title || 'Dashboard';
  }

  setUser(user) {
    if (!this.refs.email || !user) return;
    this.refs.email.textContent = user.email || '';
    this.refs.role.textContent = user.role || '';
  }

  setMenus(menus, onSelect) {
    const nav = this.refs.nav;
    if (!nav) return;
    nav.innerHTML = '';
    let lastSection = null;
    for (const menu of menus) {
      if (menu.section && menu.section !== lastSection) {
        const label = document.createElement('div');
        label.className = 'vibe-nav-section';
        label.textContent = menu.section;
        nav.appendChild(label);
        lastSection = menu.section;
      }
      const item = document.createElement('a');
      item.className = 'vibe-nav-item' + (menu.active ? ' active' : '');
      item.href = menu.route === '/' ? '/dashboard' : '/dashboard' + menu.route;
      item.innerHTML =
        (menu.icon ? `<span class="vibe-nav-icon">${escapeHtml(menu.icon)}</span>` : '') +
        `<span>${escapeHtml(menu.title)}</span>`;
      item.addEventListener('click', (event) => {
        event.preventDefault();
        onSelect(menu);
      });
      nav.appendChild(item);
    }
  }

  notify(message, type = 'info') {
    if (!this.toastHost || !message) return;
    const toast = document.createElement('div');
    toast.className = 'vibe-toast ' + type;
    toast.textContent = String(message);
    this.toastHost.appendChild(toast);
    setTimeout(() => {
      toast.classList.add('leaving');
      setTimeout(() => toast.remove(), 250);
    }, 3200);
  }
}
