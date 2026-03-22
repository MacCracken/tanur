# Tanur

> **Tanur** (Persian/Arabic: تنور — forge, kiln) — desktop LLM studio for AGNOS

[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

Tanur is a native desktop GUI for managing, training, and chatting with LLMs on AGNOS. It connects to [Irfan](https://github.com/MacCracken/ifran) (LLM management server) over Unix socket, providing a visual interface for every capability Irfan exposes — from model browsing and chat to distributed training and RLHF annotation.

Think LM Studio, but with training, evaluation, fleet management, and deep OS integration.

## Architecture

```
Tanur (this app)
  └──socket──→ Irfan (server, port 8420)
                  ├── murti (embedded, model lifecycle + backends)
                  └──socket──→ Hoosh (gateway, inference routing)
```

Tanur is a **pure GUI client**. It has no model runtime, no inference engine, no training logic. All state and computation lives in Irfan. Tanur renders the experience.

## Panels

| Panel | Irfan Endpoints | Status |
|-------|----------------|--------|
| **Models** | `GET /models`, `DELETE /models/:id`, `GET /models/discover`, `GET /marketplace/search` | Scaffolded |
| **Chat** | `POST /v1/chat/completions` (streaming) | Scaffolded |
| **Training** | `POST /training/jobs`, `GET /training/jobs/:id/stream` (SSE) | Scaffolded |
| **System** | `GET /system/status`, `GET /system/gpu/telemetry` | Scaffolded |
| **Experiments** | `POST /experiments`, `GET /experiments/:id/leaderboard` | Planned |
| **Evaluation** | `POST /eval/runs`, `GET /eval/runs/:id` | Planned |
| **Datasets** | `POST /datasets/auto-label`, `POST /datasets/augment` | Planned |
| **RAG** | `POST /rag/pipelines`, `POST /rag/query` | Planned |
| **RLHF** | `POST /rlhf/sessions`, `POST /rlhf/pairs/:id/annotate` | Planned |
| **Fleet** | `GET /fleet/nodes`, `GET /fleet/stats` | Planned |
| **Lineage** | `GET /lineage/:id/ancestry`, `GET /versions/:id/lineage` | Planned |
| **Marketplace** | `GET /marketplace/search`, `POST /marketplace/publish` | Planned |
| **Distributed** | `POST /training/distributed/jobs`, `POST .../auto-place` | Planned |

## Connection

Default: Unix socket at `/run/agnos/irfan.sock`
Fallback: TCP at `127.0.0.1:8420` (for remote Irfan instances)

```rust
// Auto-detect: tries socket first, then TCP fallback
let conn = IrfanConnection::auto_connect(
    PathBuf::from("/run/agnos/irfan.sock"),
    Some("192.168.1.100:8420".to_string()),
);
```

## Building

```bash
cargo build --release
```

Requires Rust 1.89+ (edition 2024). Native GUI via egui — no Electron, no web runtime.

## Roadmap

### Phase 1 — Core Experience
- [x] Scaffold with egui, sidebar navigation, panel structure
- [x] Connection layer (Unix socket + TCP fallback)
- [x] Models panel (list, search, delete)
- [x] Chat panel (conversations, message history)
- [x] Training panel (job list, progress bars)
- [x] System panel (hardware, GPU telemetry)
- [ ] Wire panels to live Irfan API
- [ ] AGNOS theme integration (aethersafha theme bridge)
- [ ] Async model pull with progress bar
- [ ] Streaming chat inference via SSE
- [ ] Real-time training progress via SSE
- [ ] Marketplace recipe
- [ ] 50+ tests

### Phase 2 — Training Studio
- [ ] Experiments panel (create, leaderboard, stop)
- [ ] Evaluation panel (run benchmarks, compare models)
- [ ] Datasets panel (preview, validate, auto-label, augment)
- [ ] Loss curve chart widget
- [ ] Training job creation form (method, hyperparams, LoRA config)

### Phase 3 — Advanced
- [ ] RLHF panel (annotation sessions, side-by-side A/B comparison)
- [ ] RAG panel (pipelines, drag-and-drop ingest, query with sources)
- [ ] Distributed training panel (worker placement, aggregation)
- [ ] Fleet panel (node monitoring, GPU telemetry gauges)
- [ ] Lineage panel (DAG visualization, version tree)
- [ ] Marketplace panel (browse, publish, pull from peers)
- [ ] MCP tools + agnoshi intents
- [ ] Remove `ifran-desktop` from Irfan workspace

## Reference Code

The following projects contain code and patterns to review during implementation:

| Source | What to Reference | Location |
|--------|------------------|----------|
| [Irfan](https://github.com/MacCracken/ifran) `ifran-desktop` | Existing Tauri desktop commands — models, chat, training, RLHF, system. **Superseded by Tanur** but contains working API call patterns | `/home/macro/Repos/ifran/crates/ifran-desktop/src-tauri/src/commands/` |
| [Irfan](https://github.com/MacCracken/ifran) `ifran-api` | All REST endpoint definitions, request/response types, SSE streaming patterns. **This is the API surface Tanur consumes** | `/home/macro/Repos/ifran/crates/ifran-api/src/rest/` |
| [Irfan](https://github.com/MacCracken/ifran) `ifran-types` | Shared types for all API objects (ModelInfo, TrainingJob, InferenceRequest, EvalResult, etc.) | `/home/macro/Repos/ifran/crates/ifran-types/src/` |
| [Irfan](https://github.com/MacCracken/ifran) `ifran-cli` | CLI command implementations — same API calls Tanur will make, good reference for request construction | `/home/macro/Repos/ifran/crates/ifran-cli/src/commands/` |
| [Nazar](https://github.com/MacCracken/nazar) | System monitoring GUI (egui), connects to daimon:8090 + hoosh:8088, reads /proc. **Pattern for egui + async API polling** | `/home/macro/Repos/nazar/` |
| [Jalwa](https://github.com/MacCracken/jalwa) | Desktop media player with egui GUI, library management, real-time updates. **Pattern for egui desktop app structure** | `/home/macro/Repos/jalwa/` |
| [Rasa](https://github.com/MacCracken/rasa) | Image editor with egui, MCP server integration. **Pattern for egui tool panels** | `/home/macro/Repos/rasa/` |
| [Selah](https://github.com/MacCracken/selah) | Screenshot tool with annotation UI. **Pattern for egui overlay/widget patterns** | `/home/macro/Repos/selah/` |
| [Aequi](https://github.com/anomalyco/aequi) | Tauri v2 accounting app with MCP. **Pattern for desktop app ↔ server communication** | `/home/macro/Repos/aequi/` |

## License

GPL-3.0 — see [LICENSE](LICENSE) for details.
