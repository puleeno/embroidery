import { escapeHtml } from './dom.js';

/**
 * Screen presentation strategies:
 * - builtin: host-rendered screens (can mount slots)
 * - module: a screen owned by an isolated module script
 * - composite: host regions hosting widgets contributed by any module
 */
export class ScreenPresenter {
  constructor({ app }) {
    this.app = app;
  }

  async present(screen, container, ctx) {
    container.innerHTML = '';
    if (screen.kind === 'module') return this.presentModule(screen, container, ctx);
    if (screen.kind === 'composite') return this.presentComposite(screen, container, ctx);
    if (typeof screen.render === 'function') return screen.render(container, ctx);
    container.innerHTML = `<div class="vibe-card"><p class="vibe-error">Screen '${escapeHtml(screen.id)}' has no renderer.</p></div>`;
    return () => {};
  }

  async presentModule(screen, container, ctx) {
    const wrapper = document.createElement('div');
    wrapper.className = 'vibe-module-screen';
    container.appendChild(wrapper);
    const handle = await ctx.mountIsolated(wrapper, {
      module: screen.module,
      script: screen.script,
      entry: screen.entry,
      screenId: screen.id,
      params: ctx.params,
      query: ctx.query,
      title: screen.title,
    });
    return () => handle.destroy();
  }

  async presentComposite(screen, container, ctx) {
    const cleanups = [];
    const grid = document.createElement('div');
    grid.className = 'vibe-regions';
    container.appendChild(grid);

    for (const region of screen.regions) {
      const section = document.createElement('section');
      section.className = 'vibe-region';
      section.innerHTML =
        `<header class="vibe-region-head"><h3>${escapeHtml(region.title || region.id)}</h3></header>` +
        '<div class="vibe-region-body"></div>';
      grid.appendChild(section);
      const body = section.querySelector('.vibe-region-body');
      cleanups.push(await this.mountSlot(screen, region.id, body, ctx));
    }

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

  /** Mounts every widget contributed to `screen.id + regionId`, each isolated. */
  async mountSlot(screen, regionId, container, ctx) {
    const widgets = this.app.registry.widgetsFor(screen.id, regionId, (permission) =>
      ctx.hasPermission(permission)
    );
    if (!widgets.length) {
      container.innerHTML = '<div class="vibe-slot-empty">No module panels registered here.</div>';
      return () => {};
    }

    container.innerHTML = '';
    const handles = [];
    for (const widget of widgets) {
      const card = document.createElement('article');
      card.className = 'vibe-widget';
      card.innerHTML =
        `<header class="vibe-widget-head"><span>${escapeHtml(widget.title)}</span>` +
        `<code class="vibe-module-tag">${escapeHtml(widget.module || '')}</code></header>` +
        '<div class="vibe-widget-body"></div>';
      container.appendChild(card);

      const body = card.querySelector('.vibe-widget-body');
      const handle = await ctx.mountIsolated(body, {
        module: widget.module,
        script: widget.script,
        entry: widget.entry,
        screenId: screen.id,
        params: ctx.params,
        query: { region: regionId },
        title: widget.title,
      });
      handles.push(handle);
    }

    return () => {
      for (const handle of handles) {
        try {
          handle.destroy();
        } catch (error) {
          console.error(error);
        }
      }
    };
  }
}
