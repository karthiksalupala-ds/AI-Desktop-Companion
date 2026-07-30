/**
 * Voice Inspector Panel
 */
'use strict';

class VoicePanel {
  constructor() {
    this._history = [];
    this._maxHistory = 20;
    this._speaking = false;
    this._currentText = '';
    this._totalSpeech = 0;
    this._totalDuration = 0;
    this._fallbacks = 0;
  }

  onStart(evt) {
    this._speaking = true;
    this._currentText = evt.text;
    this._renderCurrent(evt);
  }

  onEnd(evt) {
    this._speaking = false;
    this._totalSpeech++;
    this._totalDuration += evt.duration_ms || 0;
    this._history.unshift({ ...evt, text: this._currentText, ts: evt.ts });
    if (this._history.length > this._maxHistory) this._history.pop();
    this._renderCurrent(null);
    this._renderHistory();
    this._renderStats();
  }

  onFallback(evt) {
    this._fallbacks++;
    const el = document.getElementById('voice-fallback-count');
    if (el) el.textContent = this._fallbacks;
  }

  _renderCurrent(evt) {
    const el = document.getElementById('voice-current-text');
    const dot = document.getElementById('voice-status-dot');
    if (!el) return;

    if (evt) {
      el.textContent = `"${evt.text}"`;
      el.classList.remove('empty');
      el.className = 'voice-text';
      if (dot) { dot.className = 'conn-dot connected'; }
      document.getElementById('voice-provider').textContent = evt.provider || '';
    } else {
      el.textContent = 'No active speech';
      el.className = 'voice-text empty';
      if (dot) dot.className = 'conn-dot disconnected';
    }
  }

  _renderHistory() {
    const el = document.getElementById('voice-history');
    if (!el) return;
    el.innerHTML = this._history.map(h => `
      <div class="anim-row">
        <div class="anim-row-name">"${esc(h.text?.slice(0, 60))}${(h.text?.length > 60) ? '…' : ''}"</div>
        <div class="anim-row-behavior">${h.duration_ms}ms · ${h.success ? '✓' : '✗'}</div>
        <div class="anim-row-time">${new Date(h.ts).toLocaleTimeString()}</div>
      </div>
    `).join('');
  }

  _renderStats() {
    const avg = this._totalSpeech > 0 ? Math.round(this._totalDuration / this._totalSpeech) : 0;
    const el = document.getElementById('voice-stats');
    if (!el) return;
    el.innerHTML = `
      <div class="stat-card">
        <div class="stat-label">Total Utterances</div>
        <div class="stat-value purple">${this._totalSpeech}</div>
      </div>
      <div class="stat-card">
        <div class="stat-label">Avg Duration</div>
        <div class="stat-value">${avg}ms</div>
      </div>
      <div class="stat-card">
        <div class="stat-label">Fallbacks</div>
        <div class="stat-value ${this._fallbacks > 0 ? 'yellow' : ''}">${this._fallbacks}</div>
        <div class="stat-sub">Edge→SAPI switches</div>
      </div>
    `;
  }
}

function esc(s) { return String(s || '').replace(/</g,'&lt;').replace(/>/g,'&gt;'); }

window.VoicePanel = VoicePanel;
