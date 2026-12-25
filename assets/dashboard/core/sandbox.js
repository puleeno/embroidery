import { escapeHtml } from './dom.js';

const BASE_STYLES = `
:root { color-scheme: light; }
* { box-sizing: border-box; }
html, body { margin: 0; height: 100%; background: #fff; color: #171717; font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; font-size: 13px; }
#vibe-module-root { min-height: 100%; padding: 2px; }
.m-card { background: #fff; border: 1px solid #ededed; border-radius: 16px; padding: 16px; box-shadow: 0 1px 2px rgba(0,0,0,.03), 0 4px 16px rgba(0,0,0,.03); }
.m-title { margin: 0 0 6px; font-size: 16px; font-weight: 600; }
.m-muted { color: #737373; margin: 4px 0; font-size: 12px; }
.m-error { color: #b91c1c; margin: 6px 0; }
.m-row { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
.m-stack { display: flex; flex-direction: column; gap: 10px; }
.m-btn { background: #fff; color: #171717; border: 1px solid #d4d4d4; padding: 7px 12px; border-radius: 8px; cursor: pointer; font-size: 12px; box-shadow: 0 1px 2px -1px rgba(0,0,0,.02); }
.m-btn:hover { background: #f5f5f5; border-color: #c4c4c4; }
.m-btn.primary { background: #0a0a0a; border-color: #0a0a0a; color: #fff; font-weight: 600; }
.m-btn.primary:hover { background: #262626; }
.m-btn:disabled { opacity: .55; cursor: not-allowed; }
.m-input { background: #fff; border: 1px solid #d4d4d4; color: #171717; padding: 7px 10px; border-radius: 8px; font-size: 12px; min-width: 140px; }
.m-input:focus { outline: none; border-color: #0077ff; box-shadow: 0 0 0 3px rgba(53,115,246,.14); }
.m-field { display: flex; flex-direction: column; gap: 4px; font-size: 12px; color: #737373; }
.m-badge { display: inline-block; padding: 2px 8px; border-radius: 999px; font-size: 10px; font-weight: 600; text-transform: uppercase; letter-spacing: .06em; background: #f0f9ff; color: #0369a1; border: 1px solid #bae6fd; }
.m-empty { border: 1px dashed #d4d4d4; border-radius: 10px; padding: 14px; color: #737373; text-align: center; }
.m-table { width: 100%; border-collapse: collapse; font-size: 12px; }
.m-table th, .m-table td { text-align: left; padding: 8px 10px; border-bottom: 1px solid #f0f0f0; }
.m-table th { color: #737373; font-size: 10px; text-transform: uppercase; letter-spacing: .08em; background: #fafafa; }
.m-pre { background: #fafafa; border: 1px solid #e5e5e5; border-radius: 8px; padding: 10px; margin: 0; overflow: auto; font-size: 11px; color: #171717; white-space: pre-wrap; word-break: break-word; }
.m-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(120px, 1fr)); gap: 10px; }
.m-stat { background: #fff; border: 1px solid #ededed; border-radius: 10px; padding: 10px 12px; }
.m-stat strong { display: block; font-size: 20px; margin-top: 4px; }
`;

/**
 * Runtime injected into every isolated module iframe.
 * It must be fully self-contained because it is serialized with toString().
 */
function isolatedRuntime() {
  const META = window.__VIBE_META__ || {};
  const pending = new Map();
  const handlers = new Map();
  const listeners = new Map();
  let sequence = 0;

  function rpc(command, payload) {
    return new Promise(function (resolve, reject) {
      const id = ++sequence;
      pending.set(id, { resolve: resolve, reject: reject });
      parent.postMessage({ __vibe: 1, id: id, command: command, payload: payload || {} }, '*');
    });
  }

  window.addEventListener('message', function (event) {
    const message = event.data;
    if (!message || message.__vibe !== 1) return;
    if (message.event === 'bus') {
      const set = listeners.get(message.name);
      if (set) {
        Array.from(set).forEach(function (fn) {
          try {
            fn(message.payload, message.from);
          } catch (err) {
            console.error(err);
          }
        });
      }
      return;
    }
    if (message.id && pending.has(message.id)) {
      const entry = pending.get(message.id);
      pending.delete(message.id);
      if (message.ok) entry.resolve(message.data);
      else entry.reject(new Error(message.error || 'Bridge command failed'));
    }
  });

  const dashboard = {
    module: META.moduleId,
    screen: META.screenId,
    entry: META.entryId,
    params: META.params || {},
    query: META.query || {},
    user: META.user || null,
    register: function (id, fn) {
      if (typeof id === 'function') {
        fn = id;
        id = META.entryId;
      }
      handlers.set(String(id), fn);
      return dashboard;
    },
    api: {
      request: function (method, path, body) {
        return rpc('api.request', { method: method, path: path, body: body });
      },
      get: function (path) {
        return rpc('api.request', { method: 'GET', path: path });
      },
      post: function (path, body) {
        return rpc('api.request', { method: 'POST', path: path, body: body });
      },
      put: function (path, body) {
        return rpc('api.request', { method: 'PUT', path: path, body: body });
      },
      del: function (path) {
        return rpc('api.request', { method: 'DELETE', path: path });
      },
    },
    open: function (target) {
      if (typeof target === 'string') return rpc('navigate', { route: target });
      return rpc('navigate', target || {});
    },
    navigate: function (route, options) {
      return rpc('navigate', Object.assign({}, options || {}, { route: route }));
    },
    openModule: function (options) {
      return rpc('openModule', options || {});
    },
    events: {
      emit: function (name, payload) {
        return rpc('event.emit', { name: name, payload: payload });
      },
      on: function (name, fn) {
        const key = String(name);
        if (!listeners.has(key)) listeners.set(key, new Set());
        listeners.get(key).add(fn);
        return function () {
          const set = listeners.get(key);
          if (set) set.delete(fn);
        };
      },
    },
    storage: {
      get: function (key) {
        return rpc('storage.get', { key: key });
      },
      set: function (key, value) {
        return rpc('storage.set', { key: key, value: value });
      },
      remove: function (key) {
        return rpc('storage.remove', { key: key });
      },
    },
    toast: function (message, type) {
      return rpc('ui.toast', { message: message, type: type || 'info' });
    },
  };

  window.dashboard = dashboard;

  function errorMarkup(message) {
    const node = document.createElement('div');
    node.className = 'm-empty';
    node.style.color = '#f43f5e';
    node.textContent = message;
    return node.outerHTML;
  }

  window.__vibeBoot = async function () {
    const root = document.getElementById('vibe-module-root') || document.body;
    const handler = handlers.get(META.entryId) || handlers.values().next().value;
    if (typeof handler !== 'function') {
      root.innerHTML = errorMarkup('No dashboard handler registered for "' + META.entryId + '"');
      return;
    }
    const context = {
      moduleId: META.moduleId,
      screenId: META.screenId,
      entryId: META.entryId,
      params: META.params || {},
      query: META.query || {},
      user: META.user || null,
      dashboard: dashboard,
    };
    try {
      await handler(root, context);
    } catch (err) {
      console.error(err);
      root.innerHTML = errorMarkup('Module error: ' + (err && err.message ? err.message : String(err)));
    }
  };
}

function buildSandboxDocument({ source, meta }) {
  const metaJson = JSON.stringify(meta).replace(/</g, '\\u003c');
  const safeSource = String(source).replace(/<\/script/gi, '<\\/script');
  const csp = [
    "default-src 'none'",
    "script-src 'unsafe-inline'",
    "style-src 'unsafe-inline'",
    'img-src data: blob: http: https:',
    'font-src data:',
    "connect-src 'none'",
    "form-action 'none'",
    "base-uri 'none'",
    "frame-src 'none'",
  ].join('; ');
  return [
    '<!DOCTYPE html><html><head><meta charset="utf-8">',
    `<meta http-equiv="Content-Security-Policy" content="${csp}">`,
    `<style>${BASE_STYLES}</style>`,
    '</head><body><div id="vibe-module-root"></div>',
    `<script>window.__VIBE_META__ = ${metaJson};</script>`,
    `<script>(${isolatedRuntime.toString()})();</script>`,
    `<script>${safeSource}\n</script>`,
    '<script>window.__vibeBoot();</script>',
    '</body></html>',
  ].join('');
}

/**
 * Host side of the isolation boundary.
 *
 * Each module entry runs inside `sandbox="allow-scripts"` iframes (opaque
 * origin, no DOM/cookie/storage access to the dashboard, CSP blocks network).
 * All capabilities are routed through the bridge using postMessage RPC.
 */
export class SandboxHost {
  constructor({ execute } = {}) {
    this.execute = execute || (async () => {
      throw new Error('Module bridge is not configured');
    });
    this.instances = new Map();
    this.sources = new Map();
    this._onMessage = (event) => this.handleMessage(event);
    window.addEventListener('message', this._onMessage);
  }

  async loadSource(url) {
    if (this.sources.has(url)) return this.sources.get(url);
    const token = window.localStorage.getItem('vibe_paseto_token');
    const response = await fetch(url, {
      headers: token ? { Authorization: 'Bearer ' + token } : {},
    });
    if (!response.ok) {
      throw new Error('Failed to load module script (' + response.status + ')');
    }
    const source = await response.text();
    this.sources.set(url, source);
    return source;
  }

  async mount(container, options) {
    const {
      module: moduleId,
      script,
      entry,
      screenId,
      params = {},
      query = {},
      title = '',
      user = null,
    } = options || {};

    let source;
    try {
      source = await this.loadSource(script);
    } catch (error) {
      container.innerHTML = `<div class="vibe-slot-empty vibe-error">${escapeHtml(error.message)}</div>`;
      return { destroy() {} };
    }

    const iframe = document.createElement('iframe');
    iframe.className = 'vibe-isolated-frame';
    iframe.setAttribute('sandbox', 'allow-scripts');
    iframe.setAttribute('title', title || 'Module panel');
    iframe.srcdoc = buildSandboxDocument({
      source,
      meta: { moduleId, screenId, entryId: entry, params, query, user },
    });

    container.innerHTML = '';
    container.appendChild(iframe);

    const instance = {
      iframe,
      moduleId,
      screenId,
      entryId: entry,
      params,
      query,
    };
    if (iframe.contentWindow) this.instances.set(iframe.contentWindow, instance);

    return {
      iframe,
      destroy: () => {
        try {
          this.instances.delete(iframe.contentWindow);
        } catch (_) {
          // Ignore detached windows.
        }
        if (iframe.parentNode) iframe.parentNode.removeChild(iframe);
      },
    };
  }

  async handleMessage(event) {
    const message = event.data;
    const instance = event.source ? this.instances.get(event.source) : null;
    if (!message || message.__vibe !== 1 || !instance) return;
    if (typeof message.command !== 'string') return;
    try {
      const data = await this.execute(message.command, message.payload || {}, instance);
      event.source.postMessage(
        { __vibe: 1, id: message.id, ok: true, data: data === undefined ? null : data },
        '*'
      );
    } catch (error) {
      event.source.postMessage(
        {
          __vibe: 1,
          id: message.id,
          ok: false,
          error: error && error.message ? error.message : String(error),
        },
        '*'
      );
    }
  }

  broadcast(name, payload, from) {
    for (const win of this.instances.keys()) {
      try {
        win.postMessage({ __vibe: 1, event: 'bus', name, payload, from }, '*');
      } catch (_) {
        // Ignore frame that is being torn down.
      }
    }
  }

  /** Drops cached module sources so refreshed files are picked up. */
  invalidate() {
    this.sources.clear();
  }

  destroy() {
    window.removeEventListener('message', this._onMessage);
    this.instances.clear();
    this.sources.clear();
  }
}
