/**
 * ADK Connection Manager
 * Manages WebSocket connection to ws://127.0.0.1:4822/adk
 * Dispatches parsed events to registered listeners.
 * Auto-reconnects with exponential backoff.
 */
'use strict';

const ADK_WS_URL = 'ws://127.0.0.1:4822/adk';

class AdkConnection {
  constructor() {
    this._ws = null;
    this._reconnectDelay = 1500;
    this._maxDelay = 15000;
    this._reconnectTimer = null;
    this._listeners = {};   // event → [fn, ...]
    this._anyListeners = [];// fires for every event
    this._eventCount = 0;
    this._state = 'disconnected'; // 'connecting' | 'connected' | 'disconnected'
    this._onStateChange = null;   // callback(state)
  }

  /** Register handler for a specific event type */
  on(eventName, fn) {
    if (!this._listeners[eventName]) this._listeners[eventName] = [];
    this._listeners[eventName].push(fn);
  }

  /** Register handler for ALL events */
  onAny(fn) {
    this._anyListeners.push(fn);
  }

  /** Set state change callback */
  onStateChange(fn) {
    this._onStateChange = fn;
  }

  get eventCount() { return this._eventCount; }
  get state()      { return this._state; }

  connect() {
    if (this._ws && (this._ws.readyState === WebSocket.OPEN || this._ws.readyState === WebSocket.CONNECTING)) return;
    this._setState('connecting');

    try {
      this._ws = new WebSocket(ADK_WS_URL);

      this._ws.onopen = () => {
        this._setState('connected');
        this._reconnectDelay = 1500;
      };

      this._ws.onmessage = (e) => {
        try {
          const evt = JSON.parse(e.data);
          this._eventCount++;
          this._dispatch(evt);
        } catch (_) { /* ignore malformed */ }
      };

      this._ws.onclose = () => {
        this._setState('disconnected');
        this._scheduleReconnect();
      };

      this._ws.onerror = () => {
        // close will fire next
      };

    } catch (_) {
      this._setState('disconnected');
      this._scheduleReconnect();
    }
  }

  disconnect() {
    if (this._reconnectTimer) clearTimeout(this._reconnectTimer);
    if (this._ws) { this._ws.onclose = null; this._ws.close(); this._ws = null; }
    this._setState('disconnected');
  }

  _dispatch(evt) {
    const handlers = this._listeners[evt.event] || [];
    handlers.forEach(fn => { try { fn(evt); } catch(e) { console.error('[ADK]', e); } });
    this._anyListeners.forEach(fn => { try { fn(evt); } catch(e) { console.error('[ADK]', e); } });
  }

  _setState(state) {
    this._state = state;
    if (this._onStateChange) this._onStateChange(state);
  }

  _scheduleReconnect() {
    if (this._reconnectTimer) clearTimeout(this._reconnectTimer);
    this._reconnectTimer = setTimeout(() => {
      this._reconnectDelay = Math.min(this._reconnectDelay * 1.5, this._maxDelay);
      this.connect();
    }, this._reconnectDelay);
  }
}

// Global singleton
window.adkConn = new AdkConnection();
