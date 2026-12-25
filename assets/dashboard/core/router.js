/** Normalizes a location path to a dashboard-relative route (base = /dashboard). */
export function toRelativePath(pathname, base = '/dashboard') {
  if (pathname === base || pathname === base + '/') return '/';
  if (pathname.startsWith(base + '/')) return pathname.slice(base.length);
  return '/';
}

/** Parses the current URL into { path, query, params }. */
export function parseLocation(locationLike, base = '/dashboard') {
  const url = locationLike instanceof URL ? locationLike : new URL(locationLike, window.location.origin);
  const path = toRelativePath(url.pathname, base);
  const query = {};
  const params = {};
  url.searchParams.forEach((value, key) => {
    if (key === '__params') return;
    query[key] = value;
  });
  const rawParams = url.searchParams.get('__params');
  if (rawParams) {
    try {
      Object.assign(params, JSON.parse(rawParams));
    } catch (_) {
      // Ignore malformed params.
    }
  }
  return { path, query, params };
}

/**
 * History-based router. Route patterns belong to the registry; this router only
 * translates browser history events into location objects.
 */
export class Router {
  constructor({ base = '/dashboard', onChange } = {}) {
    this.base = base;
    this.onChange = onChange || (() => {});
    this.started = false;
    this._onPop = () => this.emitCurrent();
  }

  start() {
    if (!this.started) {
      window.addEventListener('popstate', this._onPop);
      this.started = true;
    }
    this.emitCurrent();
  }

  currentLocation() {
    return parseLocation(new URL(window.location.href), this.base);
  }

  emitCurrent() {
    this.onChange(this.currentLocation());
  }

  buildUrl(route, { params, query } = {}) {
    const target = String(route || '/');
    const url = new URL(this.base + (target === '/' ? '' : target), window.location.origin);
    url.searchParams.delete('__params');
    if (query && typeof query === 'object') {
      for (const [key, value] of Object.entries(query)) {
        if (value === undefined || value === null || value === '') url.searchParams.delete(key);
        else url.searchParams.set(key, String(value));
      }
    }
    if (params && typeof params === 'object' && Object.keys(params).length) {
      url.searchParams.set('__params', JSON.stringify(params));
    }
    return url;
  }

  navigate(route, { params, query, replace = false } = {}) {
    const url = this.buildUrl(route, { params, query });
    if (replace) window.history.replaceState({}, '', url);
    else window.history.pushState({}, '', url);
    this.emitCurrent();
  }

  /** Updates query parameters without triggering a route change/remount. */
  replaceQuery(query) {
    const url = new URL(window.location.href);
    for (const key of [...url.searchParams.keys()]) {
      if (key !== '__params') url.searchParams.delete(key);
    }
    for (const [key, value] of Object.entries(query || {})) {
      if (value === undefined || value === null || value === '') url.searchParams.delete(key);
      else url.searchParams.set(key, String(value));
    }
    window.history.replaceState({}, '', url);
  }
}
