# AI Desktop Companion — Developer Kit (ADK)

> **Standalone developer tooling. Not part of the production application.**

The ADK is a read-only observation layer that makes every internal decision of the
AI Desktop Companion fully observable, debuggable, and explainable.

---

## Architecture

```
Production Application          ADK (this folder)
────────────────────            ──────────────────────────────
src-tauri/                      adk/
  src/                            dashboard/     ← Developer UI
    adk/                          validators/    ← Code quality tools
      mod.rs   ← DevBus           documentation/ ← Reference docs
      server.rs ← :4822 WS        architecture/  ← System diagrams
                                  scenarios/     ← V2 placeholder
                                  replay/        ← V2 placeholder
                                  reports/       ← V2 placeholder
```

**Dependency direction:**
```
Production  →  instrumentation (src-tauri/src/adk/)  →  ADK Dashboard
```

The production app NEVER imports from `adk/`. The ADK reads from production via WebSocket.

---

## Quick Start

### 1 — Run the app

```powershell
cd c:\projects\pet
npm run dev
```

### 2 — Open the ADK Dashboard

Open `adk/dashboard/index.html` in any browser while the app is running.

The dashboard connects automatically to `ws://127.0.0.1:4822/adk`.

### 3 — Run Validators

```powershell
cd c:\projects\pet\adk\validators
cargo run
```

---

## Modules

| Module | Purpose |
|---|---|
| `dashboard/` | Live developer dashboard — Timeline, Brain, LLM, Voice, Animation, Performance, WorldState, Signals, Needs, Memory inspectors |
| `validators/` | Standalone Rust CLI that validates architecture, quality, dead code |
| `documentation/` | ADK usage guide and subsystem reference |
| `architecture/` | Architecture diagrams and module graphs |
| `scenarios/` | (V2) Scenario playbooks for automated testing |
| `replay/` | (V2) Event replay engine |
| `reports/` | (V2) Automated report generator |

---

## ADK Event Bus

The production app emits events to `ws://127.0.0.1:4822/adk`.

Every event has this envelope:
```json
{
  "ts": 1722096000000,
  "event": "brain_decision",
  "all_scores": [...],
  "winner": "Think",
  "winner_score": 0.85,
  "confidence": 0.72
}
```

See `documentation/ADK_GUIDE.md` for full event reference.
