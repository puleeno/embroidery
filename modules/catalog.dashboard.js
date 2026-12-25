/*
 * Isolated dashboard script for the `catalog` module.
 *
 * Runs inside a sandboxed iframe (opaque origin, no direct network/DOM access).
 * It registers handlers with `dashboard.register(id, fn)` and reaches host
 * capabilities only through the `dashboard` bridge (api, openModule, events).
 */
dashboard.register('catalog.products', async function (root) {
  function escapeCell(value) {
    return String(value ?? '—').replace(/[&<>"]/g, function (ch) {
      return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[ch];
    });
  }

  root.innerHTML = `
    <div class="m-card">
      <div class="m-row" style="justify-content:space-between;align-items:flex-start;">
        <div>
          <h2 class="m-title">Catalog products</h2>
          <p class="m-muted">Rendered by <strong>catalog.dashboard.js</strong> inside an isolated frame.</p>
        </div>
        <div class="m-row">
          <button class="m-btn" data-action="refresh">Refresh</button>
          <button class="m-btn primary" data-action="open-payments">Open Payments module</button>
          <button class="m-btn" data-action="open-split">Open in split workspace</button>
        </div>
      </div>
      <div data-list style="margin-top:12px;"><p class="m-muted">Loading products...</p></div>
    </div>
  `;

  var list = root.querySelector('[data-list]');

  async function load() {
    list.innerHTML = '<p class="m-muted">Loading catalog data...</p>';
    try {
      var summary = await dashboard.api.get('/api/extensions/summary');
      var postTypes = (summary.post_types || []).filter(function (type) {
        return type.module === 'catalog';
      });
      var postTypeHtml = postTypes.length
        ? '<table class="m-table"><thead><tr><th>Slug</th><th>Label</th><th>Public</th><th>Supports</th></tr></thead><tbody>' +
          postTypes
            .map(function (type) {
              return (
                '<tr><td>' + escapeCell(type.slug) + '</td><td>' + escapeCell(type.label) +
                '</td><td>' + escapeCell(type.public ? 'yes' : 'no') +
                '</td><td>' + escapeCell((type.supports || []).join(', ') || '—') + '</td></tr>'
              );
            })
            .join('') +
          '</tbody></table>'
        : '<div class="m-empty">No post types registered by the catalog module.</div>';

      var productHtml = '<div class="m-empty">Product storage is not available yet. Post types registered by the catalog module are shown above.</div>';
      try {
        var data = await dashboard.api.get('/api/v1/products');
        var items = Array.isArray(data) ? data : (data && Array.isArray(data.items) ? data.items : []);
        if (items.length) {
          productHtml =
            '<table class="m-table"><thead><tr><th>ID</th><th>Name</th><th>SKU</th><th>Price</th><th>Status</th></tr></thead><tbody>' +
            items
              .map(function (item) {
                return (
                  '<tr><td>' + escapeCell(item.id) + '</td><td>' + escapeCell(item.name || item.title) +
                  '</td><td>' + escapeCell(item.sku) + '</td><td>' + escapeCell(item.price ?? item.base_price) +
                  '</td><td>' + escapeCell(item.status) + '</td></tr>'
                );
              })
              .join('') +
            '</tbody></table>';
        }
      } catch (_) {
        // Product table is optional in this demo setup.
      }

      list.innerHTML =
        '<h3 class="m-title" style="font-size:13px;margin-top:12px;">Registered post types</h3>' + postTypeHtml +
        '<h3 class="m-title" style="font-size:13px;margin-top:16px;">Products</h3>' + productHtml;
    } catch (error) {
      list.innerHTML = '<p class="m-error">' + escapeCell(error.message) + '</p>';
    }
  }

  root.querySelector('[data-action="refresh"]').addEventListener('click', load);
  root.querySelector('[data-action="open-payments"]').addEventListener('click', function () {
    dashboard.openModule({ module: 'payment_manual' }).catch(function (error) {
      dashboard.toast(error.message, 'error');
    });
  });
  root.querySelector('[data-action="open-split"]').addEventListener('click', function () {
    dashboard.openModule({ module: 'payment_manual', view: 'workspace' }).catch(function (error) {
      dashboard.toast(error.message, 'error');
    });
  });

  // Cross-module event: payment module broadcasts when an intent is created.
  dashboard.events.on('payment:intent-created', function (payload) {
    dashboard.toast('Payment intent created for order ' + (payload && payload.order_id ? payload.order_id : '?'), 'success');
  });

  await load();
});

dashboard.register('catalog.overview', async function (root) {
  root.innerHTML = `
    <div class="m-card">
      <div class="m-row" style="justify-content:space-between;align-items:center;">
        <div>
          <h2 class="m-title">Catalog module</h2>
          <p class="m-muted">Product catalog, post types and hooks from <code>catalog.lua</code>.</p>
        </div>
        <button class="m-btn primary" data-action="open">Open catalog</button>
      </div>
      <div data-stats style="margin-top:10px;"><p class="m-muted">Loading summary...</p></div>
    </div>
  `;

  var stats = root.querySelector('[data-stats]');
  try {
    var summary = await dashboard.api.get('/api/extensions/summary');
    var postTypes = (summary.post_types || []).filter(function (type) {
      return type.module === 'catalog';
    });
    var instances = ((summary.oop && summary.oop.instances) || []).filter(function (item) {
      return item.module_id === 'catalog';
    });
    stats.innerHTML =
      '<div class="m-grid">' +
      '<div class="m-stat"><span class="m-muted">Post types</span><strong>' + postTypes.length + '</strong></div>' +
      '<div class="m-stat"><span class="m-muted">OOP instances</span><strong>' + instances.length + '</strong></div>' +
      '<div class="m-stat"><span class="m-muted">Module</span><strong style="font-size:14px;">catalog</strong></div>' +
      '</div>';
  } catch (error) {
    stats.innerHTML = '<p class="m-error">' + escapeCell(error.message) + '</p>';
  }

  root.querySelector('[data-action="open"]').addEventListener('click', function () {
    dashboard.openModule({ module: 'catalog', screen: 'catalog.products' }).catch(function (error) {
      dashboard.toast(error.message, 'error');
    });
  });
});
