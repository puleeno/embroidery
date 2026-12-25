import { escapeHtml } from './core/dom.js';
import { ApiClient } from './core/api.js';
import { EventBus } from './core/events.js';
import { ContributionRegistry } from './core/registry.js';
import { Router } from './core/router.js';
import { SandboxHost } from './core/sandbox.js';
import { ModuleBridge } from './core/bridge.js';
import { Shell } from './core/shell.js';
import { ScreenPresenter } from './core/presenter.js';
import { registerBuiltinScreens } from './screens/builtin.js';

/**
 * Composition root of the dashboard SPA.
 * Wires API, events, contribution registry, router, sandbox and presenter.
 */
class DashboardApp {
  constructor() {
    this.root = document.getElementById('vibe-root');
    this.api = new ApiClient();
    this.events = new EventBus();
    this.registry = new ContributionRegistry();
    this.shell = new Shell({
      root: this.root,
      onLogin: (credentials) => this.login(credentials),
      onLogout: () => this.logout(),
    });
    this.sandbox = new SandboxHost({
      execute: (command, payload, instance) => this.bridge.execute(command, payload, instance),
    });
    this.bridge = new ModuleBridge({ app: this });
    this.presenter = new ScreenPresenter({ app: this });
    this.router = new Router({
      base: '/dashboard',
      onChange: (location) => this.handleLocation(location),
    });
    this.user = null;
    this.activeScreen = null;
    this.routeCleanups = [];
    this.navigationId = 0;

    registerBuiltinScreens(this.registry);
  }

  async boot() {
    try {
      await this.loadRegistry();
    } catch (error) {
      console.error('[dashboard] registry load failed:', error);
    }
    if (this.api.getToken()) {
      try {
        this.user = await this.api.get('/api/auth/me');
      } catch (_) {
        this.api.setToken(null);
      }
    }
    if (!this.user) {
      this.shell.renderLogin();
      return;
    }
    this.enterApp();
  }

  async loadRegistry() {
    const snapshot = await this.api.get('/api/dashboard/registry');
    this.registry.loadSnapshot(snapshot);
    this.sandbox.invalidate();
    return snapshot;
  }

  enterApp() {
    this.shell.renderLayout();
    this.shell.setUser(this.user);
    this.refreshSidebar();
    this.router.start();
  }

  async login(credentials) {
    const data = await this.api.post('/api/auth/login', credentials);
    this.api.setToken(data.token);
    this.user = data.user;
    this.enterApp();
  }

  logout() {
    this.navigationId += 1;
    this.cleanupRoute();
    this.api.setToken(null);
    this.user = null;
    this.activeScreen = null;
    this.shell.renderLogin();
  }

  hasPermission(permission) {
    if (!permission) return true;
    return !!(
      this.user &&
      Array.isArray(this.user.permissions) &&
      this.user.permissions.includes(permission)
    );
  }

  publicUser() {
    if (!this.user) return null;
    return {
      email: this.user.email,
      role: this.user.role,
      permissions: this.user.permissions || [],
    };
  }

  notify(message, type = 'info') {
    this.shell.notify(message, type);
  }

  navigate(route, options = {}) {
    this.router.navigate(route, options);
  }

  refreshSidebar() {
    const location = this.router.currentLocation();
    const menus = this.registry
      .listMenus((permission) => this.hasPermission(permission))
      .map((menu) => ({
        ...menu,
        active:
          menu.route === location.path ||
          (menu.route !== '/' && location.path.startsWith(menu.route + '/')),
      }));
    this.shell.setMenus(menus, (menu) => this.navigate(menu.route));
  }

  cleanupRoute() {
    this.routeCleanups.splice(0).forEach((cleanup) => {
      try {
        cleanup();
      } catch (error) {
        console.error(error);
      }
    });
  }

  createContext(screen, location, params) {
    const context = {
      app: this,
      screen,
      user: this.publicUser(),
      api: this.api,
      events: this.events,
      params,
      query: location.query,
      path: location.path,
      hasPermission: (permission) => this.hasPermission(permission),
      navigate: (route, options) => this.navigate(route, options),
      replaceQuery: (query) => this.router.replaceQuery(query),
      rerender: () => this.handleLocation(this.router.currentLocation()),
      mountSlot: null,
      mountIsolated: null,
    };
    context.mountSlot = (regionId, container) =>
      this.presenter.mountSlot(screen, regionId, container, context);
    context.mountIsolated = (container, options = {}) =>
      this.sandbox.mount(container, {
        screenId: screen.id,
        params: context.params,
        query: context.query,
        user: this.publicUser(),
        title: screen.title,
        ...options,
      });
    return context;
  }

  async handleLocation(location) {
    if (!this.user) return;
    const navigationId = ++this.navigationId;
    this.cleanupRoute();

    const resolved = this.registry.resolveRoute(location.path);
    const screen = resolved ? resolved.screen : this.registry.getScreen('not-found');
    const params = Object.assign({}, resolved ? resolved.params : {}, location.params || {});
    this.activeScreen = screen;
    this.shell.setTitle(screen ? screen.title : 'Dashboard');
    this.shell.setDescription(screen ? screen.description : '');
    this.shell.setPageActions('');
    this.refreshSidebar();

    const view = this.shell.view;
    if (!view) return;
    view.innerHTML = '';
    view.scrollTop = 0;

    if (!screen) {
      view.innerHTML =
        '<div class="vibe-card"><h3>404 Not found</h3><p class="muted">This dashboard route does not exist.</p></div>';
      return;
    }
    if (!this.hasPermission(screen.permission)) {
      view.innerHTML =
        `<div class="vibe-card"><h3>403 Forbidden</h3>` +
        `<p class="muted">Your role (${escapeHtml(this.user.role)}) lacks the permission ` +
        `<code>${escapeHtml(screen.permission)}</code>.</p></div>`;
      return;
    }

    const context = this.createContext(screen, location, params);
    try {
      const cleanup = await this.presenter.present(screen, view, context);
      if (navigationId !== this.navigationId) {
        if (typeof cleanup === 'function') {
          try {
            cleanup();
          } catch (_) {
            // Ignore cleanup errors on stale renders.
          }
        }
        return;
      }
      if (typeof cleanup === 'function') this.routeCleanups.push(cleanup);
    } catch (error) {
      console.error('[dashboard] screen render failed:', screen.id, error);
      if (navigationId === this.navigationId) {
        view.innerHTML =
          `<div class="vibe-card"><h3>Screen error</h3>` +
          `<p class="vibe-error">${escapeHtml(error && error.message ? error.message : String(error))}</p></div>`;
      }
    }
  }

  /**
   * Cross-module entrypoint: open another module's screen (full page or inside
   * the workspace split view).
   */
  async openModule(payload = {}, instance = {}) {
    const moduleId = payload.module;
    if (!moduleId) throw new Error('openModule requires { module }');

    let target = null;
    if (payload.screen) {
      target =
        this.registry.getScreen(String(payload.screen)) ||
        this.registry.getScreen(`${moduleId}.${payload.screen}`);
    }
    if (!target) {
      const candidates = this.registry
        .listModuleScreens((permission) => this.hasPermission(permission))
        .filter((screen) => screen.module === moduleId);
      target = candidates[0] || null;
    }
    if (!target) throw new Error(`No dashboard screen found for module '${moduleId}'`);
    if (!this.hasPermission(target.permission)) {
      throw new Error(`Permission '${target.permission}' is required`);
    }

    if (payload.view === 'workspace') {
      const panels = new Set();
      if (instance.screenId && this.registry.getScreen(instance.screenId)) {
        panels.add(instance.screenId);
      }
      panels.add(target.id);
      this.notify(`Opened ${target.title} in workspace`);
      this.navigate('/workspace', { query: { panels: [...panels].join(',') } });
    } else {
      this.navigate(target.route, {
        params: payload.params || {},
        query: payload.query || {},
      });
    }

    this.events.emit('dashboard:module-opened', {
      module: moduleId,
      screen: target.id,
      from: instance.moduleId || 'core',
    });
    return { opened: target.id, route: target.route };
  }

  emitModuleEvent(name, payload, from) {
    this.events.emit(name, payload);
    this.sandbox.broadcast(name, payload, from);
  }
}

const app = new DashboardApp();

// Facade for inline scripts / external integrations.
window.VibeDashboard = {
  navigate: (route, options) => app.navigate(route, options),
  openModule: (options) => app.openModule(options),
  api: app.api,
  registry: app.registry,
  hasPermission: (permission) => app.hasPermission(permission),
  getUser: () => app.publicUser(),
  notify: (message, type) => app.notify(message, type),
};

app.boot();
