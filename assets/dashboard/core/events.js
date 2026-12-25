/** Observer / pub-sub used for loose coupling between dashboard parts and modules. */
export class EventBus {
  constructor() {
    this.listeners = new Map();
  }

  on(name, handler) {
    if (!this.listeners.has(name)) this.listeners.set(name, new Set());
    this.listeners.get(name).add(handler);
    return () => this.off(name, handler);
  }

  off(name, handler) {
    const set = this.listeners.get(name);
    if (set) set.delete(handler);
  }

  emit(name, payload) {
    const set = this.listeners.get(name);
    if (!set) return;
    for (const handler of [...set]) {
      try {
        handler(payload);
      } catch (error) {
        console.error('[dashboard] event handler failed:', name, error);
      }
    }
  }
}
