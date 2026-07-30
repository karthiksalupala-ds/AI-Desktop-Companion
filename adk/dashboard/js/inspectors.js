/**
 * Animation, Needs, WorldState, Signals, Memory, and Performance inspectors.
 */
'use strict';

/* ── Animation Inspector ───────────────────────────────────────────────────── */
class AnimationPanel {
  constructor() {
    this._history = [];
    this._maxHistory = 30;
    this._badge = document.getElementById('nav-badge-anim');
    this._count = 0;
  }

  onSelected(evt) {
    this._count++;
    this._history.unshift({ animation: evt.animation, behavior: evt.behavior, ts: evt.ts });
    if (this._history.length > this._maxHistory) this._history.pop();
    if (this._badge) { this._badge.textContent = this._count; this._badge.className = 'nav-badge has-data'; }
    this._render();
  }

  _render() {
    const cur = this._history[0];

    const curEl = document.getElementById('anim-current-name');
    if (curEl && cur) {
      curEl.textContent = cur.animation;
      curEl.className = 'anim-name';
    }

    const histEl = document.getElementById('anim-history-list');
    if (histEl) {
      histEl.innerHTML = this._history.slice(1).map(h => `
        <div class="anim-row">
          <div class="anim-row-name">${esc(h.animation)}</div>
          <div class="anim-row-behavior">${esc(h.behavior)}</div>
          <div class="anim-row-time">${new Date(h.ts).toLocaleTimeString()}</div>
        </div>
      `).join('');
    }
  }
}

/* ── Needs Inspector ───────────────────────────────────────────────────────── */
class NeedsPanel {
  constructor() {
    this._latest = null;
  }

  onUpdate(evt) {
    this._latest = evt.needs;
    this._render(evt.needs);
  }

  _render(n) {
    if (!n) return;
    const defs = [
      { key: 'rest',      label: 'Rest',      desc: 'Sleep & downtime need',     color: '#79c0ff' },
      { key: 'attention', label: 'Attention',  desc: 'Desire for acknowledgement', color: '#d2a8ff' },
      { key: 'curiosity', label: 'Curiosity',  desc: 'Exploration drive',          color: '#7ee787' },
      { key: 'activity',  label: 'Activity',   desc: 'Need for movement & action', color: '#ffa657' },
      { key: 'social',    label: 'Social',     desc: 'Companionship need',         color: '#ff9f9f' },
      { key: 'energy',    label: 'Energy',     desc: 'Stamina reserve',            color: '#56d364' },
    ];

    const el = document.getElementById('needs-grid');
    if (!el) return;

    el.innerHTML = defs.map(d => {
      const val = n[d.key] || 0;
      const pct = (val * 100).toFixed(1);
      const urgentClass = val < 0.25 ? 'red' : val < 0.45 ? 'yellow' : '';
      const barBg = val < 0.25 ? '#f85149' : val < 0.45 ? '#d29922' : d.color;
      return `
        <div class="need-card">
          <div class="need-header">
            <div class="need-name">${d.label}</div>
            <div class="need-value ${urgentClass}" style="color:${barBg}">${pct}%</div>
          </div>
          <div class="need-bar-wrap">
            <div class="need-bar" style="width:${pct}%;background:${barBg}"></div>
          </div>
          <div class="need-desc">${d.desc}${val < 0.25 ? ' <span style="color:var(--red)">⚠ URGENT</span>' : ''}</div>
        </div>`;
    }).join('');
  }
}

/* ── WorldState Inspector ──────────────────────────────────────────────────── */
class WorldStatePanel {
  constructor() {
    this._prev = {};
  }

  onUpdate(evt) {
    const s = evt.snapshot;
    if (!s) return;
    this._render(s);
    this._prev = { ...s };
  }

  _render(s) {
    const el = document.getElementById('worldstate-grid');
    if (!el) return;

    const rows = [
      ['active_app',          s.active_app],
      ['active_window_title', s.active_window_title],
      ['idle_secs',           s.idle_secs + 's'],
      ['cpu_percent',         s.cpu_percent?.toFixed(1) + '%'],
      ['used_memory_mb',      s.used_memory_mb + ' MB'],
      ['is_coding',           s.is_coding],
      ['is_browsing',         s.is_browsing],
      ['is_terminal',         s.is_terminal],
      ['active_ide_file',     s.active_ide_file || '—'],
      ['cursor_line',         s.cursor_line ?? '—'],
      ['error_count',         s.error_count],
      ['warning_count',       s.warning_count],
    ];

    el.innerHTML = rows.map(([k, v]) => {
      const changed = String(v) !== String(this._prev[k]);
      const isBool = v === true || v === false;
      const cls = isBool ? String(v) : (changed ? 'changed' : '');
      return `
        <div class="ws-item">
          <div class="ws-key">${k}</div>
          <div class="ws-val ${cls}">${esc(String(v))}</div>
        </div>`;
    }).join('');

    // Active signals
    const sigEl = document.getElementById('ws-active-signals');
    if (sigEl) {
      sigEl.innerHTML = (s.active_signals || []).length
        ? (s.active_signals || []).map(sig => `<span class="tag tag-green">${esc(sig)}</span>`).join(' ')
        : '<span class="muted">none</span>';
    }
  }
}

/* ── Signals Inspector ─────────────────────────────────────────────────────── */
class SignalsPanel {
  constructor() {
    this._signals = [];
    this._maxSignals = 50;
  }

  onEmit(evt) {
    this._signals.unshift({ signal: evt.signal, confidence: evt.confidence, ts: evt.ts });
    if (this._signals.length > this._maxSignals) this._signals.pop();
    this._render();
  }

  _render() {
    const el = document.getElementById('signals-list');
    if (!el) return;
    el.innerHTML = this._signals.map(s => `
      <div class="signal-item">
        <div class="signal-name">${esc(s.signal)}</div>
        <div>
          <span class="tag tag-green">${(s.confidence * 100).toFixed(0)}%</span>
        </div>
        <div class="signal-time">${new Date(s.ts).toLocaleTimeString()}</div>
      </div>
    `).join('');
  }
}

/* ── Memory Inspector ──────────────────────────────────────────────────────── */
class MemoryPanel {
  constructor() {
    this._events = [];
    this._maxEvents = 50;
    this._sessionFlags = { greeted: false, celebrated: false };
  }

  onRecorded(evt) {
    this._events.unshift({ tag: evt.tag, count: evt.short_term_count, ts: evt.ts });
    if (this._events.length > this._maxEvents) this._events.pop();
    this._sessionFlags.greeted    = evt.session_greeted;
    this._sessionFlags.celebrated = evt.session_celebrated;
    this._render();
  }

  _render() {
    const flagsEl = document.getElementById('memory-session-flags');
    if (flagsEl) {
      flagsEl.innerHTML = `
        <div class="flag ${this._sessionFlags.greeted    ? 'active' : ''}">greeted_today</div>
        <div class="flag ${this._sessionFlags.celebrated ? 'active' : ''}">celebrated_this_build</div>
      `;
    }

    const listEl = document.getElementById('memory-event-list');
    if (listEl) {
      const seen = {};
      listEl.innerHTML = this._events.map(e => {
        const isFirst = !seen[e.tag];
        seen[e.tag] = true;
        return `
          <div class="memory-event-row ${isFirst ? '' : ''}">
            <div class="memory-event-tag">${esc(e.tag)}</div>
            <div class="memory-event-count">×${e.count}</div>
            <div class="memory-event-time">${new Date(e.ts).toLocaleTimeString()}</div>
          </div>`;
      }).join('');
    }
  }
}

/* ── Performance Panel ─────────────────────────────────────────────────────── */
class PerformancePanel {
  constructor() {
    this._cpuChart  = null;
    this._ramChart  = null;
    this._tickChart = null;
    this._llmChart  = null;
    this._latencies = [];
    this._initialized = false;
  }

  initCharts() {
    if (this._initialized) return;
    this._initialized = true;

    const mk = (id, opts) => {
      const canvas = document.getElementById(id);
      if (!canvas) return null;
      return new window.LineChart(canvas, opts);
    };

    this._cpuChart  = mk('perf-cpu-canvas',  { color: '#f85149', unit: '%',  label: 'CPU', maxY: 100 });
    this._ramChart  = mk('perf-ram-canvas',  { color: '#79c0ff', unit: 'MB', label: 'RAM', maxY: 16384, minY: 0 });
    this._tickChart = mk('perf-tick-canvas', { color: '#7ee787', unit: 'ms', label: 'Tick', maxY: 200, minY: 0 });
    this._llmChart  = mk('perf-llm-canvas',  { color: '#d2a8ff', unit: 'ms', label: 'LLM', maxY: 10000, minY: 0 });
  }

  onMetrics(evt) {
    if (!this._initialized) this.initCharts();
    if (this._cpuChart) this._cpuChart.push(evt.cpu_percent);
    if (this._ramChart) this._ramChart.push(evt.ram_mb);
    const cpuEl = document.getElementById('perf-cpu-val');
    const ramEl = document.getElementById('perf-ram-val');
    if (cpuEl) cpuEl.textContent = evt.cpu_percent?.toFixed(1) + '%';
    if (ramEl) ramEl.textContent = evt.ram_mb + 'MB';
  }

  onTick(evt) {
    if (!this._initialized) this.initCharts();
    if (this._tickChart) this._tickChart.push(evt.duration_ms);
    const el = document.getElementById('perf-tick-val');
    if (el) el.textContent = evt.duration_ms?.toFixed(1) + 'ms';
  }

  onLlmLatency(latencyMs) {
    if (!this._initialized) this.initCharts();
    if (this._llmChart) this._llmChart.push(latencyMs);
    const el = document.getElementById('perf-llm-val');
    if (el) el.textContent = latencyMs + 'ms';
  }
}

function esc(s) { return String(s || '').replace(/</g,'&lt;').replace(/>/g,'&gt;'); }

window.AnimationPanel    = AnimationPanel;
window.NeedsPanel        = NeedsPanel;
window.WorldStatePanel   = WorldStatePanel;
window.SignalsPanel      = SignalsPanel;
window.MemoryPanel       = MemoryPanel;
window.PerformancePanel  = PerformancePanel;
