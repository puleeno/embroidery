import { escapeHtml, formatBytes, formatDate } from '../core/dom.js';

function statCard(label, key) {
  return `<div class="vibe-stat"><div class="vibe-stat-label">${escapeHtml(label)}</div><div class="vibe-stat-value" data-stat="${escapeHtml(key)}">…</div></div>`;
}

function regionBlock(id, title) {
  return (
    `<section class="vibe-region"><header class="vibe-region-head"><h3>${escapeHtml(title)}</h3></header>` +
    `<div class="vibe-region-body" data-region-body="${escapeHtml(id)}"></div></section>`
  );
}

function registerMenuFor(registry, screen, menu) {
  registry.registerMenu({
    id: menu.id,
    title: menu.title || screen.title,
    icon: menu.icon ?? screen.icon,
    route: screen.route,
    permission: screen.permission,
    order: screen.order,
    section: menu.section || 'Core',
    module: null,
  });
}

function countOf(value) {
  if (Array.isArray(value)) return value.length;
  if (value && Array.isArray(value.items)) return value.items.length;
  return null;
}

async function renderOverview(container, ctx) {
  container.innerHTML = `
    <div class="vibe-grid">
      ${statCard('Pages', 'pages')}
      ${statCard('Posts', 'posts')}
      ${statCard('Media', 'media')}
      ${statCard('Products', 'products')}
      ${statCard('Orders', 'orders')}
      ${statCard('Modules', 'modules')}
    </div>
    <div class="vibe-regions">
      ${regionBlock('main', 'Module panels')}
      ${regionBlock('side', 'Quick panels')}
    </div>
  `;

  const requests = [
    ['pages', '/api/pages', countOf],
    ['posts', '/api/v1/posts', countOf],
    ['media', '/api/media', countOf],
    ['products', '/api/v1/products', countOf],
    ['orders', '/api/v1/orders', countOf],
    [
      'modules',
      '/api/extensions/summary',
      (data) => {
        if (data && data.extensions && typeof data.extensions.modules === 'number') {
          return data.extensions.modules;
        }
        return countOf(data && data.modules);
      },
    ],
  ];

  for (const [key, path, extract] of requests) {
    const node = container.querySelector(`[data-stat="${key}"]`);
    ctx.api
      .get(path)
      .then((data) => {
        const value = extract(data);
        if (node) node.textContent = value === null || value === undefined ? '—' : String(value);
      })
      .catch(() => {
        if (node) node.textContent = '—';
      });
  }

  const cleanups = [];
  cleanups.push(await ctx.mountSlot('main', container.querySelector('[data-region-body="main"]')));
  cleanups.push(await ctx.mountSlot('side', container.querySelector('[data-region-body="side"]')));

  return () => {
    for (const cleanup of cleanups) {
      try {
        cleanup();
      } catch (error) {
        console.error(error);
      }
    }
  };
}

function formatCell(value) {
  if (value === null || value === undefined || value === '') return '—';
  if (typeof value === 'object') return JSON.stringify(value);
  return String(value);
}

function renderRows(rows, columns, query, total) {
  if (!rows.length) {
    return `<div class="vibe-slot-empty">${query ? 'No matching records.' : 'No records yet.'}</div>`;
  }
  const head = columns.map((column) => `<th>${escapeHtml(column.label)}</th>`).join('');
  const body = rows
    .map(
      (row) =>
        `<tr>${columns
          .map(
            (column) =>
              `<td>${column.render ? column.render(row) : escapeHtml(formatCell(row[column.key]))}</td>`
          )
          .join('')}</tr>`
    )
    .join('');
  return (
    `<div class="vibe-table-meta muted">${rows.length} of ${total} record(s)</div>` +
    `<div class="vibe-table-wrap"><table class="vibe-table"><thead><tr>${head}</tr></thead><tbody>${body}</tbody></table></div>`
  );
}

/** Resource screen strategy: one generic list/table renderer for API collections. */
function createResourceScreen({ id, title, route, icon, permission, order, description, endpoint, columns, searchKeys }) {
  return {
    id,
    title,
    route,
    icon,
    permission,
    order,
    description,
    kind: 'builtin',
    async render(container, ctx) {
      container.innerHTML = `
        <div class="vibe-card">
          <div class="vibe-toolbar">
            <input class="vibe-input" data-search placeholder="Search ${escapeHtml(title.toLowerCase())}..." />
            <button class="vibe-btn" data-refresh>Refresh</button>
          </div>
          <div data-table><p class="muted">Loading...</p></div>
        </div>
      `;
      const tableHost = container.querySelector('[data-table]');
      const searchInput = container.querySelector('[data-search]');
      let items = [];

      const draw = () => {
        const query = searchInput.value.trim().toLowerCase();
        const rows = query
          ? items.filter((item) =>
              searchKeys.some((key) => String(item[key] ?? '').toLowerCase().includes(query))
            )
          : items;
        tableHost.innerHTML = renderRows(rows, columns, query, items.length);
      };

      const load = async () => {
        tableHost.innerHTML = '<p class="muted">Loading...</p>';
        try {
          const data = await ctx.api.get(endpoint);
          items = Array.isArray(data) ? data : Array.isArray(data && data.items) ? data.items : [];
          draw();
        } catch (error) {
          tableHost.innerHTML = `<p class="vibe-error">${escapeHtml(error.message)}</p>`;
        }
      };

      searchInput.addEventListener('input', draw);
      container.querySelector('[data-refresh]').addEventListener('click', load);
      await load();
      return () => {};
    },
  };
}

async function renderModules(container, ctx) {
  const draw = async () => {
    container.innerHTML = '<div class="vibe-card"><p class="muted">Loading modules...</p></div>';
    let summary = {};
    try {
      summary = await ctx.api.get('/api/extensions/summary');
    } catch (error) {
      summary = { error: error.message };
    }
    const snapshot = ctx.app.registry.snapshot || { modules: [], menus: [], screens: [], widgets: [] };
    const modules = snapshot.modules || [];

    const rows = modules
      .map((module) => {
        const screens = (module.screens || []).map((screen) => screen.id).join(', ') || '—';
        const widgets = (module.widgets || []).map((widget) => widget.id).join(', ') || '—';
        return (
          '<tr>' +
          `<td><strong>${escapeHtml(module.module)}</strong></td>` +
          `<td>${escapeHtml(module.version || '—')}</td>` +
          `<td>${escapeHtml(module.description || '—')}</td>` +
          `<td>${(module.scripts || []).length}</td>` +
          `<td>${(module.menus || []).length}</td>` +
          `<td>${escapeHtml(screens)}</td>` +
          `<td>${escapeHtml(widgets)}</td>` +
          '</tr>'
        );
      })
      .join('');

    container.innerHTML = `
      <div class="vibe-grid">
        ${statCard('Modules', 'modules')}
        ${statCard('Screens', 'screens')}
        ${statCard('Menu items', 'menus')}
        ${statCard('Widgets', 'widgets')}
      </div>
      <div class="vibe-card">
        <div class="vibe-toolbar">
          <div>
            <h3 style="margin:0">Module registry</h3>
            <p class="muted" style="margin:4px 0 0">Dashboard contributions declared in module manifests.</p>
          </div>
          <div class="vibe-toolbar-actions">
            <button class="vibe-btn" data-refresh-registry>Refresh registry</button>
            <button class="vibe-btn" data-reload-modules>Reload Lua modules</button>
          </div>
        </div>
        ${
          modules.length
            ? `<div class="vibe-table-wrap"><table class="vibe-table"><thead><tr><th>Module</th><th>Version</th><th>Description</th><th>Scripts</th><th>Menus</th><th>Screens</th><th>Widgets</th></tr></thead><tbody>${rows}</tbody></table></div>`
            : '<div class="vibe-slot-empty">No module manifests found in the modules directory.</div>'
        }
      </div>
      <div class="vibe-card">
        <h3>Extensions summary</h3>
        <pre class="vibe-pre">${escapeHtml(JSON.stringify(summary, null, 2))}</pre>
      </div>
    `;

    const values = {
      modules: modules.length,
      screens: (snapshot.screens || []).length,
      menus: (snapshot.menus || []).length,
      widgets: (snapshot.widgets || []).length,
    };
    for (const [key, value] of Object.entries(values)) {
      const node = container.querySelector(`[data-stat="${key}"]`);
      if (node) node.textContent = String(value);
    }

    container.querySelector('[data-refresh-registry]').addEventListener('click', async () => {
      try {
        await ctx.app.loadRegistry();
        ctx.app.notify('Dashboard registry refreshed', 'success');
        await draw();
      } catch (error) {
        ctx.app.notify(error.message, 'error');
      }
    });

    container.querySelector('[data-reload-modules]').addEventListener('click', async () => {
      try {
        await ctx.api.post('/api/extensions/reload', {});
        ctx.app.notify('Lua modules reloaded', 'success');
        await draw();
      } catch (error) {
        ctx.app.notify(error.message, 'error');
      }
    });
  };

  await draw();
  return () => {};
}

function renderWorkspace(container, ctx) {
  const available = ctx.app.registry.listModuleScreens((permission) => ctx.hasPermission(permission));
  const knownIds = new Set(available.map((screen) => screen.id));

  let initial = [];
  const queryPanels = typeof ctx.query.panels === 'string' ? ctx.query.panels : '';
  if (queryPanels.trim()) {
    initial = queryPanels
      .split(',')
      .map((id) => id.trim())
      .filter((id) => knownIds.has(id));
  }
  if (!initial.length) {
    try {
      const saved = JSON.parse(window.localStorage.getItem('vibe:workspace:panels') || '[]');
      if (Array.isArray(saved)) initial = saved.filter((id) => knownIds.has(id));
    } catch (_) {
      // Ignore invalid saved state.
    }
  }

  const selected = new Set(initial);
  const cleanups = [];
  let disposed = false;

  const cleanupPanels = () => {
    cleanups.splice(0).forEach((cleanup) => {
      try {
        cleanup();
      } catch (error) {
        console.error(error);
      }
    });
  };

  const persist = () => {
    const ids = available.filter((screen) => selected.has(screen.id)).map((screen) => screen.id);
    try {
      window.localStorage.setItem('vibe:workspace:panels', JSON.stringify(ids));
    } catch (_) {
      // Storage can be unavailable in private mode.
    }
    ctx.replaceQuery({ panels: ids.length ? ids.join(',') : undefined });
    return ids;
  };

  const renderPanels = async () => {
    const grid = container.querySelector('[data-workspace-grid]');
    if (!grid) return;
    cleanupPanels();
    const screens = available.filter((screen) => selected.has(screen.id));
    if (!screens.length) {
      grid.innerHTML =
        '<div class="vibe-slot-empty">Select one or more module panels to show them together on this screen.</div>';
      return;
    }
    grid.innerHTML = '';

    for (const screen of screens) {
      const panel = document.createElement('section');
      panel.className = 'vibe-workspace-panel';
      panel.innerHTML =
        `<header class="vibe-workspace-head"><div><strong>${escapeHtml(screen.title)}</strong>` +
        `<code class="vibe-module-tag">${escapeHtml(screen.module || '')}</code></div>` +
        `<div class="vibe-panel-actions"><button class="vibe-btn" data-open-main="${escapeHtml(screen.id)}">Open</button>` +
        `<button class="vibe-btn" data-close="${escapeHtml(screen.id)}">×</button></div></header>` +
        '<div class="vibe-workspace-body"></div>';
      grid.appendChild(panel);

      panel.querySelector('[data-close]').addEventListener('click', () => toggle(screen.id, false));
      panel.querySelector('[data-open-main]').addEventListener('click', () => ctx.navigate(screen.route));

      const body = panel.querySelector('.vibe-workspace-body');
      const handle = await ctx.mountIsolated(body, {
        module: screen.module,
        script: screen.script,
        entry: screen.entry,
        screenId: screen.id,
        params: ctx.params,
        query: ctx.query,
        title: screen.title,
      });
      if (disposed) {
        handle.destroy();
        return;
      }
      cleanups.push(() => handle.destroy());
    }
  };

  const toggle = (id, checked) => {
    if (checked) selected.add(id);
    else selected.delete(id);
    container.querySelectorAll('[data-panel-toggle]').forEach((box) => {
      box.checked = selected.has(box.getAttribute('data-panel-toggle'));
    });
    persist();
    renderPanels();
  };

  const picker = available.length
    ? available
        .map(
          (screen) =>
            `<label class="vibe-chip"><input type="checkbox" data-panel-toggle="${escapeHtml(screen.id)}" ${
              selected.has(screen.id) ? 'checked' : ''
            }/><span>${escapeHtml(screen.icon || '')} ${escapeHtml(screen.title)}</span>` +
            `<small>${escapeHtml(screen.module || '')}</small></label>`
        )
        .join('')
    : '<span class="muted">No module screens available yet.</span>';

  container.innerHTML = `
    <div class="vibe-card">
      <h3 style="margin-top:0">Workspace</h3>
      <p class="muted">Combine multiple module screens on one view. Each module runs in its own isolated frame.</p>
      <div class="vibe-chip-row" data-panel-picker>${picker}</div>
    </div>
    <div class="vibe-workspace-grid" data-workspace-grid></div>
  `;

  container.querySelectorAll('[data-panel-toggle]').forEach((box) => {
    box.addEventListener('change', () => toggle(box.getAttribute('data-panel-toggle'), box.checked));
  });

  persist();
  renderPanels();

  return () => {
    disposed = true;
    cleanupPanels();
  };
}

/** Registers host-provided screens and their sidebar entries. */
export function registerBuiltinScreens(registry) {
  const screens = [
    {
      id: 'overview',
      kind: 'builtin',
      title: 'Overview',
      route: '/',
      icon: '◈',
      permission: 'dashboard:view',
      order: 0,
      description: 'Dashboard overview with module panels.',
      regions: [
        { id: 'main', title: 'Module panels' },
        { id: 'side', title: 'Quick panels' },
      ],
      render: renderOverview,
    },
    {
      id: 'workspace',
      kind: 'builtin',
      title: 'Workspace',
      route: '/workspace',
      icon: '⧉',
      permission: 'dashboard:view',
      order: 10,
      description: 'Compose several module screens on one page.',
      render: renderWorkspace,
    },
    createResourceScreen({
      id: 'pages',
      title: 'Pages',
      route: '/pages',
      icon: '▤',
      permission: 'pages:read',
      order: 20,
      description: 'Content pages.',
      endpoint: '/api/pages',
      searchKeys: ['title', 'slug', 'status'],
      columns: [
        { key: 'title', label: 'Title' },
        { key: 'slug', label: 'Slug' },
        { key: 'status', label: 'Status' },
        { key: 'updated_at', label: 'Updated', render: (row) => escapeHtml(formatDate(row.updated_at)) },
      ],
    }),
    createResourceScreen({
      id: 'posts',
      title: 'Posts',
      route: '/posts',
      icon: '✎',
      permission: 'posts:read',
      order: 25,
      description: 'Blog posts.',
      endpoint: '/api/v1/posts',
      searchKeys: ['title', 'status', 'author_id'],
      columns: [
        { key: 'title', label: 'Title' },
        { key: 'status', label: 'Status' },
        { key: 'author_id', label: 'Author' },
        { key: 'created_at', label: 'Created', render: (row) => escapeHtml(formatDate(row.created_at)) },
      ],
    }),
    createResourceScreen({
      id: 'media',
      title: 'Media',
      route: '/media',
      icon: '▣',
      permission: 'media:read',
      order: 30,
      description: 'Media library.',
      endpoint: '/api/media',
      searchKeys: ['filename', 'original_name', 'mime_type'],
      columns: [
        { key: 'original_name', label: 'File', render: (row) => escapeHtml(row.original_name || row.filename || '—') },
        { key: 'mime_type', label: 'Type' },
        { key: 'size', label: 'Size', render: (row) => escapeHtml(formatBytes(row.size)) },
        { key: 'created_at', label: 'Created', render: (row) => escapeHtml(formatDate(row.created_at)) },
      ],
    }),
    {
      id: 'modules',
      kind: 'builtin',
      title: 'Modules',
      route: '/modules',
      icon: '⚙',
      permission: 'dashboard:view',
      order: 35,
      description: 'Loaded modules and dashboard contributions.',
      render: renderModules,
    },
    {
      id: 'not-found',
      kind: 'builtin',
      title: 'Not found',
      route: '/__not-found',
      icon: '',
      permission: null,
      order: 9999,
      description: 'Fallback screen.',
      render(container) {
        container.innerHTML =
          '<div class="vibe-card"><h3>404 Not found</h3><p class="muted">This dashboard route does not exist.</p></div>';
        return () => {};
      },
    },
  ];

  for (const screen of screens) {
    registry.registerScreen(screen);
    if (screen.id === 'not-found') continue;
    registerMenuFor(registry, screen, { id: 'core.' + screen.id });
  }
}
