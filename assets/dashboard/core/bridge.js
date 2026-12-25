const API_METHODS = new Set(['GET', 'POST', 'PUT', 'PATCH', 'DELETE']);
const STORAGE_KEY = /^[a-zA-Z0-9._:-]{1,120}$/;

/**
 * Command registry + mediator between isolated module code and host services.
 * Modules never access host DOM, storage or network directly: every call is a
 * named command validated here.
 */
export class ModuleBridge {
  constructor({ app }) {
    this.app = app;
    this.commands = new Map();
    this.registerDefaultCommands();
  }

  register(command, handler) {
    this.commands.set(command, handler);
    return this;
  }

  async execute(command, payload, instance) {
    const handler = this.commands.get(command);
    if (!handler) throw new Error(`Unknown module command: ${command}`);
    return handler(payload || {}, instance || {});
  }

  registerDefaultCommands() {
    this.register('context', (_payload, instance) => ({
      moduleId: instance.moduleId,
      screenId: instance.screenId,
      entryId: instance.entryId,
      params: instance.params || {},
      query: instance.query || {},
      user: this.app.publicUser(),
    }));

    this.register('api.request', (payload) => this.requestApi(payload));
    this.register('navigate', (payload) => this.navigate(payload));
    this.register('openModule', (payload, instance) => this.app.openModule(payload, instance));
    this.register('event.emit', (payload, instance) => this.emitEvent(payload, instance));
    this.register('storage.get', (payload, instance) => this.storageGet(payload, instance));
    this.register('storage.set', (payload, instance) => this.storageSet(payload, instance));
    this.register('storage.remove', (payload, instance) => this.storageRemove(payload, instance));
    this.register('ui.toast', (payload) => {
      this.app.notify(String(payload.message || ''), payload.type || 'info');
      return { shown: true };
    });
  }

  async requestApi(payload) {
    const path = String(payload.path || '');
    if (!path.startsWith('/api/')) throw new Error('Only /api/* paths are allowed');
    const url = new URL(path, window.location.origin);
    if (url.origin !== window.location.origin) throw new Error('Cross-origin API calls are not allowed');
    const method = String(payload.method || 'GET').toUpperCase();
    if (!API_METHODS.has(method)) throw new Error(`Method '${method}' is not allowed`);
    const body = method === 'GET' ? undefined : payload.body ?? {};
    return this.app.api.request(url.pathname + url.search, { method, body });
  }

  navigate(payload) {
    let route = payload.route;
    let params = payload.params || {};
    let query = payload.query || {};

    if (!route && payload.screen) {
      const screen = this.app.registry.getScreen(String(payload.screen));
      if (!screen) throw new Error(`Unknown dashboard screen '${payload.screen}'`);
      if (!this.app.hasPermission(screen.permission)) {
        throw new Error(`Permission '${screen.permission}' is required`);
      }
      route = screen.route;
    }
    if (!route || typeof route !== 'string') throw new Error('navigate requires a route or screen');
    this.app.navigate(route, { params, query });
    return { navigated: route };
  }

  emitEvent(payload, instance) {
    const name = String(payload.name || '').trim();
    if (!name || name.length > 120) throw new Error('event.emit requires a valid event name');
    this.app.emitModuleEvent(name, payload.payload ?? null, instance.moduleId);
    return { emitted: name };
  }

  storageKey(payload, instance) {
    const key = String(payload.key || '');
    if (!STORAGE_KEY.test(key)) throw new Error('Invalid module storage key');
    if (!instance.moduleId) throw new Error('Module context is missing');
    return `vibe:module:${instance.moduleId}:${key}`;
  }

  storageGet(payload, instance) {
    const fullKey = this.storageKey(payload, instance);
    const raw = window.localStorage.getItem(fullKey);
    if (raw === null) return null;
    try {
      return JSON.parse(raw);
    } catch (_) {
      return raw;
    }
  }

  storageSet(payload, instance) {
    const fullKey = this.storageKey(payload, instance);
    window.localStorage.setItem(fullKey, JSON.stringify(payload.value ?? null));
    return { saved: true };
  }

  storageRemove(payload, instance) {
    const fullKey = this.storageKey(payload, instance);
    window.localStorage.removeItem(fullKey);
    return { removed: true };
  }
}
