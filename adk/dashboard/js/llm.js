/**
 * LLM Inspector Panel
 * Shows call history, latency, skip reasons, statistics.
 */
'use strict';

class LlmPanel {
  constructor() {
    this._calls   = [];   // last 50 LLM call records
    this._maxCalls = 50;
    this._stats = { total: 0, skipped: 0, errors: 0, totalLatency: 0 };
    this._badge = document.getElementById('nav-badge-llm');
    this._pending = {}; // behavior → {ts, task_hint, prompt_chars}
  }

  onRequested(evt) {
    this._pending[evt.behavior] = { ts: evt.ts, task_hint: evt.task_hint, prompt_chars: evt.prompt_chars };
    this._stats.total++;
  }

  onSkipped(evt) {
    this._stats.skipped++;
    this._addCall({
      behavior:    evt.behavior,
      status:      'skipped',
      reason:      evt.reason,
      latency_ms:  null,
      speech:      null,
      intent:      null,
      ts:          evt.ts,
    });
  }

  onResponse(evt) {
    this._stats.totalLatency += evt.latency_ms || 0;
    this._addCall({
      behavior:    evt.behavior,
      status:      evt.should_speak ? 'spoke' : 'silent',
      latency_ms:  evt.latency_ms,
      speech:      evt.speech,
      intent:      evt.intent,
      emotion:     evt.emotion,
      ts:          evt.ts,
    });
  }

  onError(evt) {
    this._stats.errors++;
    this._addCall({
      behavior: evt.behavior,
      status:   'error',
      error:    evt.error,
      ts:       evt.ts,
    });
    if (this._badge) this._badge.className = 'nav-badge has-error';
  }

  _addCall(record) {
    this._calls.unshift(record);
    if (this._calls.length > this._maxCalls) this._calls.pop();
    if (this._badge && record.status !== 'error') {
      this._badge.textContent = this._stats.total;
      this._badge.className = 'nav-badge has-data';
    }
    this._render();
  }

  _render() {
    this._renderStats();
    this._renderTable();
  }

  _renderStats() {
    const avgLat = this._stats.total > 0
      ? (this._stats.totalLatency / Math.max(1, this._stats.total - this._stats.skipped)).toFixed(0)
      : '—';

    const el = document.getElementById('llm-stats-row');
    if (!el) return;
    el.innerHTML = `
      <div class="stat-card">
        <div class="stat-label">Total Calls</div>
        <div class="stat-value blue">${this._stats.total}</div>
        <div class="stat-sub">LLM requests</div>
      </div>
      <div class="stat-card">
        <div class="stat-label">Skipped</div>
        <div class="stat-value yellow">${this._stats.skipped}</div>
        <div class="stat-sub">no-op decisions</div>
      </div>
      <div class="stat-card">
        <div class="stat-label">Errors</div>
        <div class="stat-value ${this._stats.errors > 0 ? 'red' : ''}">${this._stats.errors}</div>
        <div class="stat-sub">failed calls</div>
      </div>
      <div class="stat-card">
        <div class="stat-label">Avg Latency</div>
        <div class="stat-value">${avgLat}ms</div>
        <div class="stat-sub">per response</div>
      </div>
    `;
  }

  _renderTable() {
    const tbody = document.getElementById('llm-table-body');
    if (!tbody) return;

    tbody.innerHTML = this._calls.map(c => {
      const statusTag = {
        spoke:   '<span class="tag tag-green">SPOKE</span>',
        silent:  '<span class="tag tag-gray">SILENT</span>',
        skipped: '<span class="tag tag-yellow">SKIPPED</span>',
        error:   '<span class="tag tag-red">ERROR</span>',
      }[c.status] || '';

      const skipReasonTag = c.reason ? this._reasonTag(c.reason) : '';
      const latency = c.latency_ms ? `<span class="tag tag-blue">${c.latency_ms}ms</span>` : '—';

      return `<tr>
        <td><span style="color:var(--text-3)">${new Date(c.ts).toLocaleTimeString()}</span></td>
        <td><span class="mono" style="color:var(--c-brain)">${esc(c.behavior)}</span></td>
        <td>${statusTag} ${skipReasonTag}</td>
        <td>${latency}</td>
        <td style="max-width:300px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">
          ${c.speech ? `<span style="color:var(--text-1)">"${esc(c.speech.slice(0,80))}"</span>` :
            c.error  ? `<span style="color:var(--red)">${esc(c.error.slice(0,80))}</span>` :
            c.reason ? `<span style="color:var(--text-3)">${this._reasonLabel(c.reason)}</span>` : '—'}
        </td>
      </tr>`;
    }).join('');
  }

  _reasonTag(reason) {
    const map = {
      'orchestrator_busy': '<span class="tag tag-yellow">busy</span>',
      'no_api_key':        '<span class="tag tag-red">no key</span>',
      'behavior_no_llm':   '<span class="tag tag-gray">not needed</span>',
    };
    return map[reason] || `<span class="tag tag-gray">${esc(reason)}</span>`;
  }

  _reasonLabel(reason) {
    return {
      'orchestrator_busy': 'Orchestrator was busy',
      'no_api_key':        'OPENROUTER_API_KEY not set',
      'behavior_no_llm':   'This behavior does not use LLM',
    }[reason] || reason;
  }
}

function esc(s) { return String(s).replace(/</g,'&lt;').replace(/>/g,'&gt;'); }

window.LlmPanel = LlmPanel;
