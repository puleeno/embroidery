import { escapeHtml } from './dom.js';

/** Owns DOM for login, application chrome (sidebar/page header) and toasts.
 *  Inset neutral sidebar with store switcher, search, grouped nav and account
 *  footer; no top bar — the page's own header is the only chrome above content.
 */
export class Shell {
  constructor({ root, onLogin, onLogout }) {
    this.root = root;
    this.onLogin = onLogin;
    this.onLogout = onLogout;
    this.toastHost = document.getElementById('vibe-toasts');
    this.menus = [];
    this.onSelectMenu = () => {};
    this.searchQuery = '';
    this.refs = {};
  }

  renderLogin(errorMessage = '') {
    this.refs = {};
    this.root.innerHTML = `
      <div class="vibe-login-wrap">
        <form class="vibe-login-card" id="vibe-login-form">
          <div class="vibe-login-head">
            <span class="vibe-brand-dot"></span>
            <div>
              <h1>Embroidery Admin</h1>
              <p class="muted">Sign in to manage your store</p>
            </div>
          </div>
          ${errorMessage ? `<div class="vibe-error" style="margin-bottom:14px;">${escapeHtml(errorMessage)}</div>` : ''}
          <div class="vibe-field">
            <label for="vibe-login-email">Email address</label>
            <input id="vibe-login-email" name="email" type="email" value="admin@embroidery.local" required />
          </div>
          <div class="vibe-field">
            <label for="vibe-login-password">Password</label>
            <input id="vibe-login-password" name="password" type="password" value="password" required />
          </div>
          <div class="vibe-field">
            <label for="vibe-login-role">Sign in as role</label>
            <select id="vibe-login-role" name="role">
              <option value="admin">Admin (Full Access)</option>
              <option value="manager">Manager (Content, Media & Team)</option>
              <option value="editor">Editor (Content + Media)</option>
              <option value="user">User (Account)</option>
              <option value="guest">Guest (Read Only)</option>
              <option value="root">Root (Owner / Technician only)</option>
            </select>
            <span class="muted">Root requires an owner email (RBAC_ROOT_EMAILS).</span>
          </div>
          <button class="vibe-btn primary vibe-login-submit" type="submit">Sign In</button>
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
          <div class="vibe-sidebar-head">
            <button class="vibe-store-switch" type="button" id="vibe-store-switch">
              <span class="vibe-brand-dot"></span>
              <span class="vibe-store-meta">
                <strong>Embroidery Studio</strong>
                <small>Store admin</small>
              </span>
              <span class="vibe-chevron" aria-hidden="true">▾</span>
            </button>
            <label class="vibe-sidebar-search">
              <span aria-hidden="true">⌕</span>
              <input id="vibe-nav-search" type="search" placeholder="Search navigation..." autocomplete="off" />
            </label>
          </div>
          <nav class="vibe-nav" id="vibe-nav"></nav>
          <div class="vibe-sidebar-bottom">
            <a class="vibe-nav-item" href="/editor" target="_blank" rel="noopener">
              <span class="vibe-nav-icon">↗</span><span>Live Editor</span>
            </a>
          </div>
          <div class="vibe-sidebar-footer">
            <span class="vibe-avatar" id="vibe-user-avatar">A</span>
            <span class="vibe-user-meta">
              <strong id="vibe-user-email"></strong>
              <small id="vibe-user-role"></small>
            </span>
            <button class="vibe-icon-btn" id="vibe-logout" title="Log out" aria-label="Log out">⎋</button>
          </div>
        </aside>
        <div class="vibe-main">
          <header class="vibe-page-header">
            <div class="vibe-page-heading">
              <h1 id="vibe-page-title">Dashboard</h1>
              <p id="vibe-page-description" class="muted"></p>
            </div>
            <div class="vibe-page-actions" id="vibe-page-actions"></div>
          </header>
          <main class="vibe-view" id="vibe-view"></main>
        </div>
      </div>
    `;

    this.refs = {
      nav: this.root.querySelector('#vibe-nav'),
      title: this.root.querySelector('#vibe-page-title'),
      description: this.root.querySelector('#vibe-page-description'),
      actions: this.root.querySelector('#vibe-page-actions'),
      email: this.root.querySelector('#vibe-user-email'),
      role: this.root.querySelector('#vibe-user-role'),
      avatar: this.root.querySelector('#vibe-user-avatar'),
      search: this.root.querySelector('#vibe-nav-search'),
      logout: this.root.querySelector('#vibe-logout'),
      view: this.root.querySelector('#vibe-view'),
    };
    this.refs.logout.addEventListener('click', () => this.onLogout());
    this.refs.search.addEventListener('input', (event) => {
      this.searchQuery = event.target.value.trim().toLowerCase();
      this.paintMenus();
    });
  }

  get view() {
    return this.refs.view || null;
  }

  setTitle(title) {
    if (this.refs.title) this.refs.title.textContent = title || 'Dashboard';
  }

  setDescription(description) {
    if (this.refs.description) this.refs.description.textContent = description || '';
  }

  setPageActions(html = '') {
    if (this.refs.actions) this.refs.actions.innerHTML = html;
  }

  setUser(user) {
    if (!this.refs.email || !user) return;
    this.refs.email.textContent = user.email || '';
    this.refs.role.textContent = user.role || '';
    this.refs.avatar.textContent = (user.email || 'A').trim().charAt(0).toUpperCase();
  }

  setMenus(menus, onSelect) {
    this.menus = menus || [];
    this.onSelectMenu = onSelect || (() => {});
    this.paintMenus();
  }

  paintMenus() {
    const nav = this.refs.nav;
    if (!nav) return;
    nav.innerHTML = '';
    let lastSection = null;
    for (const menu of this.menus) {
      const hay = `${menu.title || ''} ${menu.route || ''}`.toLowerCase();
      if (this.searchQuery && !hay.includes(this.searchQuery)) continue;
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
        this.onSelectMenu(menu);
      });
      nav.appendChild(item);
    }
    if (!nav.children.length) {
      nav.innerHTML = '<p class="muted" style="padding:10px;">No matching links</p>';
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
