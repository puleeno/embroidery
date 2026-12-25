const TOKEN_KEY = 'vibe_paseto_token';

export class ApiError extends Error {
  constructor(message, status) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
  }
}

/** Thin facade over fetch: token handling, JSON parsing and error normalization. */
export class ApiClient {
  constructor({ baseUrl = '', storage = window.localStorage } = {}) {
    this.baseUrl = baseUrl;
    this.storage = storage;
  }

  getToken() {
    return this.storage.getItem(TOKEN_KEY);
  }

  setToken(token) {
    if (token) this.storage.setItem(TOKEN_KEY, token);
    else this.storage.removeItem(TOKEN_KEY);
  }

  async request(path, { method = 'GET', body, headers = {} } = {}) {
    const init = {
      method,
      headers: Object.assign({ 'Content-Type': 'application/json' }, headers),
    };
    const token = this.getToken();
    if (token) init.headers.Authorization = 'Bearer ' + token;
    if (body !== undefined) init.body = typeof body === 'string' ? body : JSON.stringify(body);

    const response = await fetch(this.baseUrl + path, init);
    const payload = await response.json().catch(() => ({}));
    if (!response.ok || payload.success === false) {
      throw new ApiError(payload.error || 'HTTP ' + response.status, response.status);
    }
    return payload.data !== undefined ? payload.data : payload;
  }

  get(path) {
    return this.request(path);
  }

  post(path, body) {
    return this.request(path, { method: 'POST', body: body ?? {} });
  }

  put(path, body) {
    return this.request(path, { method: 'PUT', body });
  }

  del(path) {
    return this.request(path, { method: 'DELETE' });
  }
}
