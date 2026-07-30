/**
 * ADK Dashboard — Main Orchestrator
 * Wires panels to connection, handles navigation, updates UI chrome.
 */
'use strict';

(function () {
  // ── Panel instances ────────────────────────────────────────────────────────
  const timeline    = new TimelinePanel();
  const brain       = new BrainPanel();
  const llm         = new LlmPanel();
  const voice       = new VoicePanel();
  const animation   = new AnimationPanel();
  const needs       = new NeedsPanel();
  const worldState  = new WorldStatePanel();
  const signals     = new SignalsPanel();
  const memory      = new MemoryPanel();
  const perf        = new PerformancePanel();

  // ── Navigation ─────────────────────────────────────────────────────────────
  const navItems = document.querySelectorAll('.nav-item[data-panel]');
  const panels   = document.querySelectorAll('.panel[data-panel]');

  function showPanel(panelId) {
    panels.forEach(p => p.classList.toggle('active', p.dataset.panel === panelId));
    navItems.forEach(n => n.classList.toggle('active', n.dataset.panel === panelId));
    if (panelId === 'performance') perf.initCharts();
    localStorage.setItem('adk-active-panel', panelId);
  }

  navItems.forEach(n => n.addEventListener('click', () => showPanel(n.dataset.panel)));

  const savedPanel = localStorage.getItem('adk-active-panel') || 'timeline';
  showPanel(savedPanel);

  // ── Emotion display ────────────────────────────────────────────────────────
  const MOOD_COLORS = {
    Neutral:   { color: '#8b949e', bg: '#1c2128' },
    Happy:     { color: '#7ee787', bg: '#1a3a20' },
    Concerned: { color: '#f85149', bg: '#490202' },
    Focused:   { color: '#79c0ff', bg: '#0d2a40' },
    Lonely:    { color: '#bc8cff', bg: '#2a1a40' },
    Curious:   { color: '#ffa657', bg: '#3a2008' },
    Tired:     { color: '#6e7681', bg: '#1a1f27' },
    Excited:   { color: '#56d364', bg: '#0a2a10' },
  };

  function updateEmotionBar(mood, intensity, valence) {
    const cfg = MOOD_COLORS[mood] || MOOD_COLORS.Neutral;
    const badge = document.getElementById('emotion-badge');
    const fill  = document.getElementById('emotion-intensity-fill');
    const label = document.getElementById('emotion-valence');
    if (badge) {
      badge.textContent = mood;
      badge.style.borderColor = cfg.color;
      badge.style.color       = cfg.color;
      badge.style.background  = cfg.bg;
    }
    if (fill)  { fill.style.width      = (intensity * 100).toFixed(1) + '%'; fill.style.background = cfg.color; }
    if (label) { label.textContent = `valence: ${valence >= 0 ? '+' : ''}${valence.toFixed(2)}`; }
  }

  // ── Connection state UI ────────────────────────────────────────────────────
  function updateConnUI(state) {
    const dot  = document.getElementById('conn-dot');
    const text = document.getElementById('conn-text');
    const bar  = document.getElementById('status-bar');

    if (dot)  dot.className  = `conn-dot ${state}`;
    if (text) { text.textContent = state; text.className = `conn-text ${state}`; }
    if (bar)  bar.className  = `status-bar ${state === 'connected' ? '' : 'disconnected'}`;

    const portEl = document.getElementById('status-port');
    if (portEl) portEl.textContent = state === 'connected' ? ':4822' : 'offline';
  }

  // ── Event routing ──────────────────────────────────────────────────────────
  const conn = window.adkConn;

  conn.onStateChange(state => updateConnUI(state));

  conn.onAny(evt => {
    // All events → timeline
    timeline.push(evt);

    // Event counter
    const ctr = document.getElementById('event-count');
    if (ctr) ctr.textContent = conn.eventCount;

    // Last event status bar
    const lastEvt = document.getElementById('status-last-event');
    if (lastEvt) lastEvt.textContent = evt.event;

    // Timestamp
    const ts = document.getElementById('status-ts');
    if (ts) ts.textContent = new Date(evt.ts).toLocaleTimeString();
  });

  // Brain
  conn.on('brain_decision',   e => brain.onDecision(e));
  conn.on('brain_tick',       e => { brain.onTick(e); perf.onTick(e); });
  conn.on('emotion_changed',  e => { updateEmotionBar(e.mood, e.intensity, e.valence); });

  // LLM
  conn.on('llm_requested',  e => llm.onRequested(e));
  conn.on('llm_skipped',    e => llm.onSkipped(e));
  conn.on('llm_response',   e => { llm.onResponse(e); perf.onLlmLatency(e.latency_ms); });
  conn.on('llm_error',      e => llm.onError(e));

  // Voice
  conn.on('voice_start',    e => voice.onStart(e));
  conn.on('voice_end',      e => voice.onEnd(e));
  conn.on('voice_fallback', e => voice.onFallback(e));

  // Animation
  conn.on('animation_selected', e => animation.onSelected(e));

  // System / Performance
  conn.on('system_metrics',     e => perf.onMetrics(e));

  // WorldState & Signals
  conn.on('world_state_update', e => worldState.onUpdate(e));
  conn.on('signal_emitted',     e => signals.onEmit(e));

  // Needs
  conn.on('needs_update',       e => needs.onUpdate(e));

  // Memory
  conn.on('memory_recorded',    e => memory.onRecorded(e));

  // IDE badges
  conn.on('ide_connected',    () => {
    const b = document.getElementById('nav-badge-ide');
    if (b) { b.textContent = 'live'; b.className = 'nav-badge has-data'; }
    const indicator = document.getElementById('ide-status');
    if (indicator) { indicator.textContent = '✓ VS Code Connected'; indicator.style.color = 'var(--green)'; }
  });

  conn.on('ide_disconnected', () => {
    const b = document.getElementById('nav-badge-ide');
    if (b) { b.textContent = 'off'; b.className = 'nav-badge'; }
    const indicator = document.getElementById('ide-status');
    if (indicator) { indicator.textContent = '✗ VS Code Disconnected'; indicator.style.color = 'var(--red)'; }
  });

  // ── Connect ────────────────────────────────────────────────────────────────
  updateConnUI('connecting');
  conn.connect();

  // ── Validator (inline, reads output from pre element) ─────────────────────
  document.getElementById('btn-run-validators')?.addEventListener('click', () => {
    const out = document.getElementById('validator-output');
    if (!out) return;
    out.innerHTML = `<div class="validator-line-info">Validators run as a standalone Rust binary.</div>
<div class="validator-line-info">Open a terminal and run:</div>
<div class="validator-line-header" style="margin-top:8px;">  cd adk\\validators</div>
<div class="validator-line-header">  cargo run</div>
<div class="validator-line-info" style="margin-top:8px;">The validator analyses the src-tauri/src directory and</div>
<div class="validator-line-info">reports any architecture, quality, or coupling violations.</div>`;
  });

  // ── Clock ─────────────────────────────────────────────────────────────────
  function updateClock() {
    const el = document.getElementById('status-clock');
    if (el) el.textContent = new Date().toLocaleTimeString();
  }
  updateClock();
  setInterval(updateClock, 1000);

  console.log('[ADK] Dashboard v1.0 ready — connecting to ws://127.0.0.1:4822/adk');
})();
