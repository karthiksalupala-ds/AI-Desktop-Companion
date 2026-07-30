/**
 * Timeline Panel
 * Chronological event list with per-subsystem colour coding, filtering, and JSON detail.
 */
'use strict';

const SUBSYSTEM_MAP = {
  brain_tick:          { label: 'Brain',     dot: 'dot-brain',   chip: 'brain'   },
  brain_decision:      { label: 'Brain',     dot: 'dot-brain',   chip: 'brain'   },
  emotion_changed:     { label: 'Emotion',   dot: 'dot-emotion',  chip: 'brain'   },
  needs_update:        { label: 'Needs',     dot: 'dot-needs',   chip: 'brain'   },
  world_state_update:  { label: 'Context',   dot: 'dot-context', chip: 'context' },
  signal_emitted:      { label: 'Signal',    dot: 'dot-context', chip: 'context' },
  llm_requested:       { label: 'LLM',       dot: 'dot-llm',     chip: 'llm'     },
  llm_skipped:         { label: 'LLM',       dot: 'dot-llm',     chip: 'llm'     },
  llm_response:        { label: 'LLM',       dot: 'dot-llm',     chip: 'llm'     },
  llm_error:           { label: 'LLM',       dot: 'dot-llm',     chip: 'llm'     },
  voice_start:         { label: 'Voice',     dot: 'dot-voice',   chip: 'voice'   },
  voice_end:           { label: 'Voice',     dot: 'dot-voice',   chip: 'voice'   },
  voice_fallback:      { label: 'Voice',     dot: 'dot-voice',   chip: 'voice'   },
  animation_selected:  { label: 'Animation', dot: 'dot-anim',    chip: 'anim'    },
  ide_connected:       { label: 'IDE',       dot: 'dot-ide',     chip: 'ide'     },
  ide_disconnected:    { label: 'IDE',       dot: 'dot-ide',     chip: 'ide'     },
  ide_event_received:  { label: 'IDE',       dot: 'dot-ide',     chip: 'ide'     },
  observation_ingested:{ label: 'Observer',  dot: 'dot-obs',     chip: 'obs'     },
  system_metrics:      { label: 'System',    dot: 'dot-system',  chip: 'system'  },
  memory_recorded:     { label: 'Memory',    dot: 'dot-memory',  chip: 'brain'   },
};

function summarise(evt) {
  switch (evt.event) {
    case 'brain_tick':        return `${evt.tick_type} — ${evt.duration_ms?.toFixed(1)}ms`;
    case 'brain_decision':    return `Winner: ${evt.winner} (${evt.winner_score?.toFixed(2)}) · conf ${(evt.confidence * 100).toFixed(0)}%`;
    case 'emotion_changed':   return `${evt.mood} · intensity ${evt.intensity?.toFixed(2)} · trigger: ${evt.trigger}`;
    case 'needs_update':      return needsSummary(evt.needs);
    case 'world_state_update':return `app=${evt.snapshot?.active_app || '?'} idle=${evt.snapshot?.idle_secs}s`;
    case 'signal_emitted':    return evt.signal;
    case 'llm_requested':     return `behavior=${evt.behavior} · ${evt.prompt_chars} chars`;
    case 'llm_skipped':       return `behavior=${evt.behavior} · reason: ${evt.reason}`;
    case 'llm_response':      return `${evt.behavior} · ${evt.latency_ms}ms · "${trunc(evt.speech, 60)}"`;
    case 'llm_error':         return `${evt.behavior} · ${evt.error}`;
    case 'voice_start':       return `"${trunc(evt.text, 70)}" via ${evt.provider}`;
    case 'voice_end':         return `${evt.success ? '✓' : '✗'} ${evt.duration_ms}ms`;
    case 'voice_fallback':    return `${evt.from} → ${evt.to}`;
    case 'animation_selected':return `${evt.animation} for ${evt.behavior}`;
    case 'ide_connected':     return 'VS Code extension connected';
    case 'ide_disconnected':  return `Disconnected: ${evt.reason}`;
    case 'ide_event_received':return `${evt.event_type}${evt.file ? ' · ' + shortPath(evt.file) : ''}`;
    case 'observation_ingested': return `${evt.kind}${evt.summary ? ' · ' + evt.summary : ''}`;
    case 'system_metrics':    return `CPU ${evt.cpu_percent?.toFixed(1)}% · RAM ${evt.ram_mb}MB`;
    case 'memory_recorded':   return `tag=${evt.tag} · count=${evt.short_term_count}`;
    default: return '';
  }
}

function needsSummary(n) {
  if (!n) return '';
  return `rest=${(n.rest*100).toFixed(0)}% att=${(n.attention*100).toFixed(0)}% soc=${(n.social*100).toFixed(0)}%`;
}

function trunc(s, n) { return s && s.length > n ? s.slice(0, n) + '…' : s || ''; }
function shortPath(p) { return p ? p.split(/[/\\]/).pop() : ''; }

function fmtTime(ts) {
  const d = new Date(ts);
  return `${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}.${String(d.getMilliseconds()).padStart(3,'0')}`;
}
function pad(n) { return String(n).padStart(2, '0'); }

class TimelinePanel {
  constructor() {
    this._events  = [];
    this._maxEvts = 1000;
    this._filters = new Set(); // active chip filters ('brain', 'llm', etc.)
    this._search  = '';
    this._list    = document.getElementById('timeline-list');
    this._badge   = document.getElementById('nav-badge-timeline');
    this._total   = 0;

    this._bindFilters();
    this._bindSearch();
  }

  push(evt) {
    this._total++;
    if (this._events.length >= this._maxEvts) this._events.shift();
    this._events.push(evt);
    if (this._badge) this._badge.textContent = this._total;

    // Only render if this event passes active filter
    if (this._passes(evt)) {
      this._renderEvent(evt, true);
    }
  }

  _passes(evt) {
    const meta = SUBSYSTEM_MAP[evt.event] || {};
    if (this._filters.size > 0 && !this._filters.has(meta.chip)) return false;
    if (this._search) {
      const needle = this._search.toLowerCase();
      const hay = (evt.event + ' ' + summarise(evt)).toLowerCase();
      if (!hay.includes(needle)) return false;
    }
    return true;
  }

  _renderEvent(evt, prepend = false) {
    const meta = SUBSYSTEM_MAP[evt.event] || { label: evt.event, dot: 'dot-default', chip: 'default' };
    const sum  = summarise(evt);

    const li = document.createElement('li');
    li.className = 'tl-event';
    li.dataset.event = evt.event;
    li.innerHTML = `
      <div class="tl-time">${fmtTime(evt.ts)}</div>
      <div class="tl-connector">
        <div class="tl-dot ${meta.dot}"></div>
        <div class="tl-line"></div>
      </div>
      <div class="tl-body">
        <div style="display:flex;align-items:center;gap:6px;">
          <span class="tl-event-name">${evt.event}</span>
          ${evt.duration_ms !== undefined ? `<span class="tl-dur">${evt.duration_ms.toFixed(1)}ms</span>` : ''}
          ${evt.latency_ms  !== undefined ? `<span class="tl-dur tag tag-yellow">${evt.latency_ms}ms</span>` : ''}
        </div>
        ${sum ? `<div class="tl-summary">${esc(sum)}</div>` : ''}
        <pre class="tl-detail">${esc(JSON.stringify(evt, null, 2))}</pre>
      </div>
    `;

    li.addEventListener('click', () => li.classList.toggle('expanded'));

    if (prepend && this._list.firstChild) {
      this._list.insertBefore(li, this._list.firstChild);
    } else {
      this._list.appendChild(li);
    }

    // Trim rendered list
    while (this._list.children.length > this._maxEvts) {
      this._list.removeChild(this._list.lastChild);
    }
  }

  _rebuildList() {
    this._list.innerHTML = '';
    [...this._events].reverse().filter(e => this._passes(e)).slice(0, 500).forEach(e => {
      this._renderEvent(e, false);
    });
  }

  _bindFilters() {
    document.querySelectorAll('.chip[data-filter]').forEach(chip => {
      chip.addEventListener('click', () => {
        const f = chip.dataset.filter;
        if (this._filters.has(f)) { this._filters.delete(f); chip.classList.remove('active'); }
        else { this._filters.add(f); chip.classList.add('active'); }
        this._rebuildList();
      });
    });
  }

  _bindSearch() {
    const inp = document.getElementById('timeline-search');
    if (!inp) return;
    inp.addEventListener('input', () => {
      this._search = inp.value.trim();
      this._rebuildList();
    });
  }
}

function esc(s) {
  return String(s)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;');
}

window.TimelinePanel = TimelinePanel;
window.SUBSYSTEM_MAP = SUBSYSTEM_MAP;
