const SAFE_ID = /^[a-z0-9][a-z0-9._-]*$/;

function normalizeId(value) {
  const id = String(value || '').trim().toLowerCase();
  return SAFE_ID.test(id) ? id : null;
}

function normalizeRoute(route) {
  let value = String(route || '').trim();
  const queryIndex = value.indexOf('?');
  if (queryIndex !== -1) value = value.slice(0, queryIndex);
  if (!value.startsWith('/')) value = '/' + value;
  value = value.replace(/\/+$/, '');
  return value || '/';
}

/** Compiles a route pattern such as `/catalog/product/:id` into a matcher. */
export function compileRoute(pattern) {
  const normalized = normalizeRoute(pattern);
  const segments = normalized.split('/').filter(Boolean);
  const keys = [];
  let staticCount = 0;
  const source = segments
    .map((segment) => {
      if (segment.startsWith(':')) {
        keys.push(segment.slice(1));
        return '([^/]+)';
      }
      staticCount += 1;
      return segment.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    })
    .join('/');
  const regex = new RegExp('^/' + source + (segments.length ? '/?$' : '$'));
  return {
    regex,
    keys,
    score: staticCount * 10 + segments.length,
    match(path) {
      const result = regex.exec(path);
      if (!result) return null;
      const params = {};
      keys.forEach((key, index) => {
        params[key] = decodeURIComponent(result[index + 1]);
      });
      return params;
    },
  };
}

export function moduleAssetUrl(moduleId, file) {
  return `/api/dashboard/modules/${encodeURIComponent(moduleId)}/asset/${encodeURIComponent(file)}`;
}

/**
 * Registry for dashboard contributions (menus, screens, widgets).
 * Built-in screens are registered directly; module contributions are adapted
 * from the `GET /api/dashboard/registry` snapshot.
 */
export class ContributionRegistry {
  constructor() {
    this.screens = new Map();
    this.menus = new Map();
    this.widgets = new Map();
    this.snapshot = { modules: [], menus: [], screens: [], widgets: [] };
  }

  registerScreen(input) {
    const id = normalizeId(input && input.id);
    if (!id) throw new Error('Invalid dashboard screen id');
    const route = normalizeRoute(input.route);
    const descriptor = {
      kind: input.kind || 'builtin',
      id,
      title: String(input.title || id),
      route,
      icon: input.icon || '',
      permission: input.permission || null,
      description: input.description || '',
      order: Number.isFinite(input.order) ? input.order : 100,
      module: input.module || null,
      regions: Array.isArray(input.regions)
        ? input.regions
            .filter((region) => region && region.id)
            .map((region) => ({ id: normalizeId(region.id) || String(region.id), title: region.title || '' }))
        : [],
      script: input.script || null,
      entry: input.entry || id,
      render: typeof input.render === 'function' ? input.render : null,
    };
    descriptor.compiled = compileRoute(route);
    this.screens.set(id, descriptor);
    return descriptor;
  }

  registerMenu(input) {
    const id = normalizeId(input && input.id);
    if (!id) throw new Error('Invalid dashboard menu id');
    const descriptor = {
      id,
      title: String(input.title || id),
      icon: input.icon || '',
      route: normalizeRoute(input.route),
      permission: input.permission || null,
      section: input.section || null,
      order: Number.isFinite(input.order) ? input.order : 100,
      module: input.module || null,
    };
    this.menus.set(id, descriptor);
    return descriptor;
  }

  registerWidget(input) {
    const id = normalizeId(input && input.id);
    if (!id) throw new Error('Invalid dashboard widget id');
    if (!input.screen || !input.region || !input.script) {
      throw new Error('Widget requires screen, region and script');
    }
    const descriptor = {
      id,
      title: String(input.title || id),
      screen: String(input.screen),
      region: String(input.region),
      permission: input.permission || null,
      description: input.description || '',
      order: Number.isFinite(input.order) ? input.order : 100,
      module: input.module || null,
      script: input.script,
      entry: input.entry || id,
    };
    this.widgets.set(id, descriptor);
    return descriptor;
  }

  /** Replaces only the module-contributed descriptors; built-ins stay intact. */
  loadSnapshot(snapshot) {
    const data = snapshot || {};
    this.snapshot = {
      modules: data.modules || [],
      menus: data.menus || [],
      screens: data.screens || [],
      widgets: data.widgets || [],
    };

    for (const map of [this.screens, this.menus, this.widgets]) {
      for (const [key, item] of [...map.entries()]) {
        if (item.module) map.delete(key);
      }
    }

    for (const module of this.snapshot.modules) {
      const moduleId = normalizeId(module.module) || String(module.module || '').trim();
      if (!moduleId) continue;

      for (const menu of module.menus || []) {
        const id = normalizeId(menu.id);
        if (!id) continue;
        const existing = this.menus.get(id);
        if (existing && !existing.module) continue;
        this.registerMenu({
          ...menu,
          id,
          module: moduleId,
          section: menu.section || 'Modules',
        });
      }

      for (const screen of module.screens || []) {
        const id = normalizeId(screen.id);
        if (!id) continue;
        const existing = this.screens.get(id);
        if (existing && !existing.module) continue;
        const script = screen.script ? moduleAssetUrl(moduleId, screen.script) : null;
        this.registerScreen({
          ...screen,
          id,
          module: moduleId,
          kind: script ? 'module' : 'composite',
          script,
          entry: screen.entry || id,
          regions: screen.regions || [],
        });
      }

      for (const widget of module.widgets || []) {
        const id = normalizeId(widget.id);
        if (!id || !widget.script) continue;
        const existing = this.widgets.get(id);
        if (existing && !existing.module) continue;
        this.registerWidget({
          ...widget,
          id,
          module: moduleId,
          script: moduleAssetUrl(moduleId, widget.script),
          entry: widget.entry || id,
        });
      }
    }

    return this.snapshot;
  }

  listMenus(hasPermission = () => true) {
    return [...this.menus.values()]
      .filter((menu) => hasPermission(menu.permission))
      .sort((a, b) => a.order - b.order || a.id.localeCompare(b.id))
      .map((menu) => ({ ...menu }));
  }

  widgetsFor(screenId, regionId, hasPermission = () => true) {
    return [...this.widgets.values()]
      .filter(
        (widget) =>
          widget.screen === screenId &&
          widget.region === regionId &&
          hasPermission(widget.permission)
      )
      .sort((a, b) => a.order - b.order || a.id.localeCompare(b.id));
  }

  listModuleScreens(hasPermission = () => true) {
    return [...this.screens.values()]
      .filter(
        (screen) =>
          screen.kind === 'module' &&
          screen.module &&
          screen.script &&
          hasPermission(screen.permission)
      )
      .sort(
        (a, b) =>
          String(a.module).localeCompare(String(b.module)) ||
          a.order - b.order ||
          a.id.localeCompare(b.id)
      );
  }

  getScreen(id) {
    return this.screens.get(id) || null;
  }

  resolveRoute(path) {
    const normalized = normalizeRoute(path);
    const matches = [];
    for (const screen of this.screens.values()) {
      if (screen.route === '/__not-found') continue;
      const params = screen.compiled.match(normalized);
      if (params) matches.push({ screen, params, score: screen.compiled.score });
    }
    matches.sort(
      (a, b) => b.score - a.score || a.screen.order - b.screen.order || a.screen.id.localeCompare(b.screen.id)
    );
    return matches[0] || null;
  }
}
