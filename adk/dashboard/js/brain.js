/**
 * Brain Inspector Panel
 * Shows all 17 BehaviorKind scores as bars, winner highlighted, confidence meter.
 */
'use strict';

class BrainPanel {
  constructor() {
    this._lastDecision = null;
    this._tickCount    = 0;
    this._badge        = document.getElementById('nav-badge-brain');
  }

  onDecision(evt) {
    this._lastDecision = evt;
    this._tickCount++;
    if (this._badge) { this._badge.textContent = this._tickCount; this._badge.className = 'nav-badge has-data'; }
    this._render(evt);
    this._updateEmotionBar(evt);
  }

  onTick(evt) {
    const el = document.getElementById('brain-last-tick');
    if (el) el.textContent = `Last tick: ${evt.tick_type} · ${evt.duration_ms?.toFixed(1)}ms`;
  }

  _render(evt) {
    const container = document.getElementById('brain-decision-container');
    if (!container) return;

    const scores = [...(evt.all_scores || [])].sort((a, b) => b.score - a.score);
    const maxScore = scores.length ? scores[0].score : 1;
    const conf = evt.confidence || 0;

    // Confidence colour
    const confColor = conf < 0.4 ? '#f85149' : conf < 0.65 ? '#d29922' : '#3fb950';

    container.innerHTML = `
      <div class="brain-decision-card">
        <div class="brain-card-header">
          <div>
            <div class="brain-winner-label">Winning Behavior</div>
            <div class="brain-winner-name">${esc(evt.winner)}</div>
          </div>
          <div class="brain-score-badge">${evt.winner_score?.toFixed(3)}</div>
        </div>

        <div class="brain-meta">
          <div class="brain-meta-item">
            <span class="label">LLM</span>
            <span class="val ${evt.needs_llm ? 'yes' : 'no'}">${evt.needs_llm ? '✓ required' : '✗ skip'}</span>
          </div>
          <div class="brain-meta-item">
            <span class="label">Voice</span>
            <span class="val ${evt.needs_voice ? 'yes' : 'no'}">${evt.needs_voice ? '✓ required' : '✗ skip'}</span>
          </div>
          <div class="brain-meta-item">
            <span class="label">Animation</span>
            <span class="val yes">✓ always</span>
          </div>
          <div class="brain-meta-item">
            <span class="label">Tick #</span>
            <span class="val">${this._tickCount}</span>
          </div>
          <div class="brain-meta-item">
            <span class="label">Time</span>
            <span class="val">${new Date(evt.ts).toLocaleTimeString()}</span>
          </div>
        </div>

        <div class="confidence-wrap">
          <div class="confidence-label">Confidence: <span style="color:${confColor};font-family:var(--font-mono);">${(conf * 100).toFixed(1)}%</span></div>
          <div class="confidence-bar-wrap">
            <div class="confidence-bar" style="width:${(conf * 100).toFixed(1)}%"></div>
          </div>
        </div>

        <div class="score-bars">
          <div style="font-size:11px;font-weight:600;text-transform:uppercase;letter-spacing:.08em;color:var(--text-3);margin-bottom:8px;">
            All Behavior Scores
          </div>
          ${scores.map(s => {
            const isWinner = s.behavior === evt.winner;
            const pct = maxScore > 0 ? (s.score / maxScore) * 100 : 0;
            const barColor = isWinner ? 'var(--c-brain)' : (pct > 50 ? '#444c56' : '#2d333b');
            return `
              <div class="score-row ${isWinner ? 'winner' : ''}">
                <div class="score-name">${esc(s.behavior)}</div>
                <div class="score-bar-wrap">
                  <div class="score-bar" style="width:${pct.toFixed(1)}%;background:${barColor}"></div>
                </div>
                <div class="score-val" style="color:${isWinner ? 'var(--c-brain)' : ''}">${s.score.toFixed(3)}</div>
              </div>`;
          }).join('')}
        </div>

        ${evt.rejected_top3 && evt.rejected_top3.length ? `
        <div style="padding:0 16px 12px;">
          <div style="font-size:11px;font-weight:600;text-transform:uppercase;letter-spacing:.08em;color:var(--text-3);margin-bottom:6px;">Runner-up Behaviors</div>
          <div style="display:flex;gap:8px;flex-wrap:wrap;">
            ${evt.rejected_top3.map(s => `
              <div style="padding:4px 10px;background:var(--bg-2);border:1px solid var(--border);border-radius:var(--radius);font-size:11px;font-family:var(--font-mono);">
                <span style="color:var(--text-2)">${esc(s.behavior)}</span>
                <span style="color:var(--text-3);margin-left:6px">${s.score.toFixed(3)}</span>
              </div>`).join('')}
          </div>
        </div>` : ''}
      </div>
    `;
  }

  _updateEmotionBar(evt) {
    // Emotion state is updated by emoting_changed events, but we use the brain panel header too
  }
}

function esc(s) { return String(s).replace(/</g,'&lt;').replace(/>/g,'&gt;'); }

window.BrainPanel = BrainPanel;
