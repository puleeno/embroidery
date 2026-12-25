/*
 * Isolated dashboard script for the `payment_manual` module.
 *
 * Demonstrates calling the module's own Lua provider through the dashboard API
 * bridge and opening another module's screen from an isolated frame.
 */
dashboard.register('payment_manual.gateway', async function (root) {
  root.innerHTML = `
    <div class="m-card">
      <div class="m-row" style="justify-content:space-between;align-items:flex-start;">
        <div>
          <h2 class="m-title">Manual bank transfer</h2>
          <p class="m-muted">Provider <code>manual_bank</code> from <strong>payment_manual.lua</strong>.</p>
        </div>
        <div class="m-row">
          <button class="m-btn" data-action="open-catalog">Open Catalog module</button>
          <button class="m-btn" data-action="open-catalog-split">Open Catalog in workspace</button>
        </div>
      </div>
      <form data-form class="m-row" style="margin-top:12px;align-items:flex-end;">
        <label class="m-field">Order ID
          <input class="m-input" name="order_id" value="order_demo_1" required />
        </label>
        <label class="m-field">Amount
          <input class="m-input" name="amount" type="number" value="250000" min="0" required />
        </label>
        <button class="m-btn primary" type="submit">Create payment intent</button>
      </form>
      <pre class="m-pre" data-result style="margin-top:12px;">No request sent yet.</pre>
    </div>
  `;

  var form = root.querySelector('[data-form]');
  var result = root.querySelector('[data-result]');

  form.addEventListener('submit', async function (event) {
    event.preventDefault();
    var data = new FormData(form);
    var orderId = String(data.get('order_id') || '');
    var amount = Number(data.get('amount') || 0);
    result.textContent = 'Dispatching to manual_bank:create_intent...';
    try {
      var response = await dashboard.api.post('/api/extensions/dispatch', {
        kind: 'payment',
        provider_id: 'manual_bank',
        action: 'create_intent',
        payload: { order_id: orderId, amount: amount },
      });
      result.textContent = JSON.stringify(response, null, 2);
      dashboard.toast('Payment intent created', 'success');
      dashboard.events.emit('payment:intent-created', { order_id: orderId, amount: amount });
    } catch (error) {
      result.textContent = 'Error: ' + error.message;
    }
  });

  root.querySelector('[data-action="open-catalog"]').addEventListener('click', function () {
    dashboard.openModule({ module: 'catalog' }).catch(function (error) {
      dashboard.toast(error.message, 'error');
    });
  });
  root.querySelector('[data-action="open-catalog-split"]').addEventListener('click', function () {
    dashboard.openModule({ module: 'catalog', view: 'workspace' }).catch(function (error) {
      dashboard.toast(error.message, 'error');
    });
  });
});

dashboard.register('payment_manual.overview', async function (root) {
  root.innerHTML = `
    <div class="m-card">
      <h2 class="m-title">Manual payment</h2>
      <p class="m-muted">Bank transfer gateway exposed by the payment_manual module.</p>
      <div class="m-row" style="margin-top:10px;">
        <span class="m-badge">manual_bank</span>
        <button class="m-btn primary" data-action="open">Open gateway</button>
      </div>
      <pre class="m-pre" data-feed style="margin-top:10px;">Waiting for payment events...</pre>
    </div>
  `;

  var feed = root.querySelector('[data-feed]');
  dashboard.events.on('payment:intent-created', function (payload) {
    feed.textContent = 'Event payment:intent-created -> ' + JSON.stringify(payload);
  });

  root.querySelector('[data-action="open"]').addEventListener('click', function () {
    dashboard.openModule({ module: 'payment_manual', screen: 'payment_manual.gateway' }).catch(function (error) {
      dashboard.toast(error.message, 'error');
    });
  });
});
