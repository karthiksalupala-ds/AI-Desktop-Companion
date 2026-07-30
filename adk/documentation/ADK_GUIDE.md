# ADK Guide — AI Desktop Companion Developer Kit

## What is the ADK?

The ADK (Developer Kit) is a completely separate, read-only observation layer.
It exists only for developers. The production application never depends on it.

The ADK answers every question a developer might have without guessing:

| Question | Where to look |
|---|---|
| Why did Brain pick this behavior? | Brain Inspector |
| Why was LLM called / skipped? | LLM Inspector |
| Why did Voice speak / stay silent? | Voice Inspector |
| Why was this animation played? | Animation Inspector |
| What is WorldState right now? | WorldState Inspector |
| What signals are active? | Signals Inspector |
| Which needs are urgent? | Needs Inspector |
| What is in short-term memory? | Memory Inspector |
| How is CPU/RAM doing? | Performance Panel |
| Is VS Code extension connected? | IDE Inspector |
| Is the architecture correct? | Validators |

---

## Dependency Direction

```
Production (src-tauri/)
    ↓  emit(AdkEvent)
ADK Instrumentation (src-tauri/src/adk/)
    ↓  WebSocket ws://127.0.0.1:4822/adk
ADK Dashboard (adk/dashboard/)
```

The production app NEVER reads from the ADK.
The ADK NEVER modifies the production app.

---

## Event Reference

All events are JSON with a timestamp envelope:

```json
{
  "ts": 1722096000000,
  "event": "<event_name>",
  ... event-specific fields ...
}
```

### Brain Events

**`brain_tick`** — fired every brain loop iteration
```json
{
  "ts": 1722096000000,
  "event": "brain_tick",
  "tick_type": "observation",
  "duration_ms": 1.2
}
```
`tick_type`: `"observation"` | `"slow_tick"` | `"need_urgent"`

---

**`brain_decision`** — the core decision event
```json
{
  "event": "brain_decision",
  "all_scores": [{"behavior": "Think", "score": 0.85}, ...],
  "winner": "Think",
  "winner_score": 0.85,
  "rejected_top3": [{"behavior": "Observe", "score": 0.62}, ...],
  "confidence": 0.73,
  "needs_llm": true,
  "needs_voice": true,
  "needs_anim": true
}
```

> **confidence** = `winner_score / (winner_score + second_score)`
> Values > 0.65 = decisive. Values < 0.4 = ambiguous decision.

---

**`emotion_changed`** — mood transition
```json
{
  "event": "emotion_changed",
  "mood": "Happy",
  "intensity": 0.8,
  "valence": 0.6,
  "trigger": "BuildSuccess"
}
```
`mood` values: `Neutral` | `Happy` | `Concerned` | `Focused` | `Lonely` | `Curious` | `Tired` | `Excited`

---

**`needs_update`** — all six needs snapshot
```json
{
  "event": "needs_update",
  "needs": {
    "rest": 0.82, "attention": 0.75, "curiosity": 0.60,
    "activity": 0.70, "social": 0.55, "energy": 0.80
  }
}
```
Values below `0.25` are considered urgent and trigger a need-driven brain tick.

---

### LLM Events

**`llm_requested`** — LLM call initiated
```json
{"event": "llm_requested", "behavior": "ExplainError", "task_hint": "...", "prompt_chars": 842}
```

**`llm_skipped`** — LLM call bypassed
```json
{"event": "llm_skipped", "behavior": "Rest", "reason": "behavior_no_llm"}
```
`reason` values:
- `"orchestrator_busy"` — previous LLM call still in progress
- `"no_api_key"` — `OPENROUTER_API_KEY` not set
- `"behavior_no_llm"` — this behavior never uses LLM (e.g., Rest, Dance)

**`llm_response`** — LLM call completed
```json
{"event": "llm_response", "behavior": "Greet", "latency_ms": 1240, "speech": "Hello! How's it going?", "intent": "greet", "emotion": "happy", "should_speak": true}
```

**`llm_error`** — LLM call failed
```json
{"event": "llm_error", "behavior": "ExplainError", "error": "429 Too Many Requests"}
```

---

### Voice Events

**`voice_start`** — TTS started
```json
{"event": "voice_start", "text": "Hello!", "provider": "edge_tts"}
```

**`voice_end`** — TTS completed
```json
{"event": "voice_end", "duration_ms": 1800, "success": true}
```

**`voice_fallback`** — Edge TTS failed, SAPI used
```json
{"event": "voice_fallback", "from": "edge_tts", "to": "sapi", "text": "..."}
```

---

### Animation Events

**`animation_selected`** — animation chosen for behavior
```json
{"event": "animation_selected", "behavior": "Think", "animation": "think_001.json", "pool_size": 0}
```

---

### System Events

**`system_metrics`** — CPU + RAM (from SystemObserver, every 30s)
```json
{"event": "system_metrics", "cpu_percent": 12.5, "ram_mb": 4096}
```

**`world_state_update`** — full WorldState snapshot (after each ingestion)
```json
{
  "event": "world_state_update",
  "snapshot": {
    "active_app": "Code.exe",
    "active_window_title": "main.rs - pet",
    "idle_secs": 0,
    "cpu_percent": 12.5,
    "used_memory_mb": 4096,
    "is_coding": true,
    "is_browsing": false,
    "is_terminal": false,
    "active_ide_file": "src/main.rs",
    "cursor_line": 42,
    "error_count": 0,
    "warning_count": 3,
    "active_signals": ["UserIsTyping", "FileSaved"]
  }
}
```

---

## Running the Dashboard

1. Start the production app: `npm run dev` (from project root)
2. Open `adk/dashboard/index.html` in your browser
3. Dashboard auto-connects to `ws://127.0.0.1:4822/adk`
4. Last 500 events are replayed on connection

## Running Validators

```powershell
cd c:\projects\pet\adk\validators
cargo run
```

Exit code 0 = all gates pass. Exit code 1 = one or more gates failed.
