import { escapeHtml } from '../core/dom.js';

/**
 * Roles & Access screen: renders the RBAC policy (hierarchy, permissions,
 * permission matrix) from `GET /api/auth/roles`.
 */
export async function renderRolesScreen(container, ctx) {
  container.innerHTML = '<div class="vibe-card"><p class="muted">Loading roles...</p></div>';
  let data;
  try {
    data = await ctx.api.get('/api/auth/roles');
  } catch (error) {
    container.innerHTML = `<div class="vibe-card"><p class="vibe-error">${escapeHtml(error.message)}</p></div>`;
    return () => {};
  }

  const roles = (data && data.roles) || [];
  const permissions = (data && data.permissions) || [];
  const currentRole = (ctx.user && ctx.user.role) || '';

  const cards = roles
    .map((role) => {
      const active = role.id === currentRole;
      return (
        `<div class="vibe-role-card${active ? ' active' : ''}">` +
        `<div class="vibe-role-head"><strong>${escapeHtml(role.label)}</strong>` +
        `<code class="vibe-module-tag">${escapeHtml(role.id)}</code>` +
        (role.root_only ? '<span class="vibe-badge warning">Owner only</span>' : '') +
        (active ? '<span class="vibe-badge ok">Your role</span>' : '') +
        `</div>` +
        `<p class="muted">${escapeHtml(role.description)}</p>` +
        `<p class="muted">Level ${escapeHtml(String(role.level))} · ${(role.permissions || []).length} permission(s)</p>` +
        `</div>`
      );
    })
    .join('');

  const head = `<tr><th>Permission</th>${roles
    .map((role) => `<th>${escapeHtml(role.label)}</th>`)
    .join('')}</tr>`;
  const body = permissions
    .map((perm) => {
      const cells = roles
        .map((role) => {
          const allowed =
            role.id === 'root' || (Array.isArray(role.permissions) && role.permissions.includes(perm.id));
          return `<td>${allowed ? '<span class="vibe-badge ok">✓</span>' : '<span class="muted">—</span>'}</td>`;
        })
        .join('');
      return (
        `<tr><td><strong>${escapeHtml(perm.id)}</strong>` +
        `<div class="muted">${escapeHtml(perm.label)}</div>` +
        (perm.root_only ? '<span class="vibe-badge warning">Root only</span>' : '') +
        `</td>${cells}</tr>`
      );
    })
    .join('');

  container.innerHTML = `
    <div class="vibe-card">
      <h3 style="margin-top:0">Role hierarchy</h3>
      <p class="muted">Roles inherit the permissions of the role below them. Root is reserved for owners and technicians.</p>
      <div class="vibe-role-grid">${cards}</div>
    </div>
    <div class="vibe-card">
      <h3 style="margin-top:0">Permission matrix</h3>
      <div class="vibe-table-wrap">
        <table class="vibe-table"><thead>${head}</thead><tbody>${body}</tbody></table>
      </div>
    </div>
  `;
  return () => {};
}
