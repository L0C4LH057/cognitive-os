<div align="center">

# 🧠 Cognitive OS (COS)

**Your life, compiled.**  
A local-first, ultra-lean personal knowledge graph & cognitive operating system powered by **Rust**, **SQLite WAL + FTS5**, **petgraph**, and **Next.js**.

[![Rust](https://img.shields.io/badge/engine-Rust_2.0-orange?logo=rust)](./cos-engine)
[![Next.js](https://img.shields.io/badge/frontend-Next.js_16-black?logo=next.js)](./src)
[![Storage](https://img.shields.io/badge/storage-SQLite_WAL_+_FTS5-003B57?logo=sqlite)](./cos-engine/src/db)
[![MCP](https://img.shields.io/badge/MCP-JSON--RPC_2.0-7F77DD)](./cos-engine/src/api/mcp.rs)
[![Memory](https://img.shields.io/badge/idle_RAM-~10_MB-1D9E75)](#performance)
[![Tests](https://img.shields.io/badge/tests-10%2F10_passing-brightgreen)](#testing)
[![CI](https://github.com/L0C4LH057/cognitive-os/actions/workflows/ci.yml/badge.svg)](https://github.com/L0C4LH057/cognitive-os/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)

[Quick Start](#-quick-start) · [Philosophy](#-philosophy) · [Architecture](#-architecture) · [API & MCP](#-api--mcp-reference) · [Contributing](#-contributing)

</div>

---

## ✨ Why Cognitive OS?

Most "second brain" tools are either flat vector dumps that lose structure and history, or bloated cloud stacks requiring Neo4j, Redis, Celery, Postgres, and gigabytes of RAM.

**COS** takes a different path: a **single ~11 MB native Rust binary** that compiles your notes, PDFs, spreadsheets, Word docs, and WhatsApp exports into a living, bi-temporal knowledge graph — with **zero external infrastructure**.

- **⚡ Zero-LLM fast path** — Pure-Rust parsing, keyword domain classification, regex/entity triple extraction, and fuzzy Jaro-Winkler entity resolution run locally in milliseconds. LLMs are only used when needed.
- **🏛️ Spatial Memory Palace** — Organizes your life into **6 Wings** (*Goals, Finance, Projects, People, Personal, Knowledge*), **Rooms** (entities/concepts), immutable **Drawers** (original source files indexed in FTS5), and emergent cross-domain **Tunnels**.
- **⏳ Bi-temporal memory** — Every edge and fact tracks `valid_from`, `valid_until`, and `ingested_at` so you can see how your life evolves over time.
- **🔍 Hybrid RAG (RRF)** — *Ask COS* fuses **SQLite FTS5 BM25** (nodes + verbatim drawers) with **weighted spreading activation** over `petgraph` using **Reciprocal Rank Fusion**, returning grounded answers with real citations.
- **🧬 Living Metabolism** — Self-healing passes (`lint`, `decay`, `resurface`, `horizon`, `red_team`) keep your graph accurate, surface contradictions, and measure cognitive coherence ($\kappa$).
- **🔌 Multi-provider + Ollama + MCP** — Unified streaming LLM router supporting Anthropic, Gemini, DeepSeek, Moonshot, OpenAI, and **local Ollama** — plus a native **MCP JSON-RPC 2.0** server so agents like Claude Code or Cursor can query your brain directly.

---

## 📊 Performance

Measured on the optimized release binary (`cos-engine/target/release/cos-engine`):

| Metric | Result |
|--------|--------|
| **Release binary size** | **11 MB** (single standalone executable) |
| **Idle memory (RSS)** | **10.1 MB** |
| **Active memory (after ingest + tunnels + insights + chat + lint)** | **23.6 MB** |
| **External services required** | **0** (no Redis, Celery, Neo4j, or Postgres) |
| **Metabolism `lint` pass** | **0 ms** |
| **Unit & integration suite** | **7/7 passed in 0.26s** |

---

## 🧭 Philosophy

1. **Verbatim truth first** — Original documents are stored untouched inside immutable Drawers. Derived knowledge can always be recompiled.
2. **Ultra-compact context (AAAK)** — Every conversation opens with a compressed wake-up snapshot (`BRAIN[27n,50e,10t] | FIN:... | PRO:...`) under ~200 tokens so >95% of your LLM context window stays free for reasoning.
3. **Emergent cross-domain insight** — Real value lives where domains collide. COS discovers **Tunnels** using Normalized Pointwise Mutual Information (NPMI) across your document corpus and persists *Connection*, *Pattern*, and *Evolution* insights to your Life Mirror.
4. **Local-first & private** — Runs completely offline with zero-LLM fallback or local Ollama.

---

## 🏗️ Architecture

```mermaid
flowchart LR
    UI["Next.js Frontend\n(Life Mirror · Brain · Ask)"] -->|HTTP / SSE| API["cos-engine (Axum / Tokio)"]
    Agents["AI Agents\n(MCP JSON-RPC 2.0)"] --> API
    API --> Ingest["Pure-Rust Ingestion\n(PDF · DOCX · XLSX · CSV · JSON · MD)"]
    API --> Intel["Intelligence Layer\n(AAAK · Hybrid RRF · Insights · Chat)"]
    API --> Meta["Knowledge Metabolism\n(lint · decay · resurface · horizon · red_team)"]
    Ingest --> DB["SQLite (WAL + FTS5)\nSingle Source of Truth"]
    Intel --> DB
    Meta --> DB
    DB <--> Graph["In-Memory petgraph\n(Spreading Activation · NPMI Tunnels · κ)"]
    Intel --> LLM["Unified LLM Router\n(Anthropic · Gemini · OpenAI · DeepSeek · Ollama)"]
```

### Repository Structure

```text
cognitive-os/
├── cos-engine/              # Rust backend (Axum + Tokio + SQLite WAL/FTS5 + petgraph)
│   ├── Cargo.toml
│   └── src/
│       ├── api/             # REST, SSE streaming & MCP JSON-RPC 2.0 routes
│       ├── db/              # Schema migrations, FTS5 indexes, typed repository
│       ├── graph/           # Spreading activation, NPMI tunnels, coherence (κ)
│       ├── ingestion/       # Parsers, classifier, triple extractor, fuzzy linker
│       ├── intelligence/    # LLM router, AAAK, hybrid RRF retrieval, insights, chat
│       ├── metabolism/      # Self-healing graph passes
│       ├── auth.rs          # HS256 JWT verification + DEV_MODE guard
│       └── scheduler.rs     # Lightweight in-process background metabolism
├── src/                     # Next.js 16 frontend (App Router, Tailwind, Three.js)
└── cos-backend/             # Legacy Python prototype (kept for reference)
```

---

## 🚀 Quick Start

### Prerequisites
- **Rust** (stable toolchain) — [install via rustup](https://rustup.rs/)
- **Node.js 20+** (for the Next.js UI)

### 1. Clone the repository
```bash
git clone https://github.com/L0C4LH057/cognitive-os.git
cd cognitive-os
```

### 2. Run the Rust Engine (`cos-engine`)
```bash
cd cos-engine
cargo run --release
```
The API boots on `http://127.0.0.1:8000` with zero external services required. Verify with:
```bash
curl http://127.0.0.1:8000/health
```

### 3. Run the Next.js Frontend
In a second terminal from the repo root:
```bash
npm install
npm run dev
```
Open `http://localhost:3000`.

### 4. Optional: Configure LLM Providers
`cos-engine` works offline in zero-LLM mode out of the box. To enable full conversational synthesis, set any supported provider key in `cos-engine/.env`:

```env
# Server
DEV_MODE=true
PORT=8000
DATA_DIR=data
JWT_SECRET=replace-with-a-strong-random-secret

# Pick one or more (automatic priority & fallback):
ANTHROPIC_API_KEY=
GEMINI_API_KEY=
DEEPSEEK_API_KEY=
MOONSHOT_API_KEY=
OPENAI_API_KEY=

# Or run 100% locally with Ollama:
OLLAMA_BASE_URL=http://localhost:11434
OLLAMA_MODEL=llama3.2
```

---

## 🔌 API & MCP Reference

| Area | Method & Endpoint | Description |
|------|-------------------|-------------|
| **Health** | `GET /health` | Engine version, status, active LLM providers |
| **Ingest** | `POST /api/ingest/upload` | Upload PDF, DOCX, XLSX, CSV, JSON/WhatsApp, TXT/MD |
| **Ingest** | `POST /api/ingest/text` | Directly ingest a raw text note |
| **Ingest** | `GET /api/ingest/status/:file_id` | Poll compilation progress |
| **Ingest** | `GET /api/ingest/history` | List all stored Drawers |
| **Graph** | `GET /api/graph/full` | Nodes, edges & stats (optional `domain`, `born_before`) |
| **Graph** | `GET /api/graph/stats` | Counts, coherence ($\kappa$), entropy & domain breakdown |
| **Graph** | `GET /api/graph/tunnels` | Discovered NPMI cross-domain bridges |
| **Graph** | `GET /api/graph/timeline` | Monthly growth frames |
| **Insights** | `GET /api/insights/feed` | Persisted Life Mirror feed |
| **Insights** | `GET /api/insights/digest` | Dynamic weekly summary & metrics |
| **Chat** | `POST /api/conversation/message` | Grounded SSE stream (`event: meta`, `data:`, `event: done`) |
| **Metabolism** | `POST /api/metabolism/run/:pass` | Run `lint`, `decay`, `resurface`, `horizon`, or `red_team` |
| **MCP** | `POST /api/mcp` | JSON-RPC 2.0 (`initialize`, `tools/list`, `tools/call`) |

### Connecting via MCP (Claude Code, Cursor, Antigravity & Codex)

Give your AI coding agent persistent, temporal, local-first memory in **one command**:

```bash
# Preview configs for all 4 clients without modifying any files
./cos-engine/target/release/cos-engine setup

# Install into a specific client (creates a .bak backup & preserves existing servers)
./cos-engine/target/release/cos-engine setup --client claude
./cos-engine/target/release/cos-engine setup --client cursor
./cos-engine/target/release/cos-engine setup --client antigravity
./cos-engine/target/release/cos-engine setup --client codex

# Or install into all 4 clients at once
./cos-engine/target/release/cos-engine setup --all

# Check your shared brain (~/.cognitive-os/data) and diagnose client configs
./cos-engine/target/release/cos-engine status
./cos-engine/target/release/cos-engine doctor
```

**Available MCP Tools (9):** `get_wakeup_context`, `query_knowledge_graph`, `remember_note`, `get_domain_nodes`, `get_node_neighborhood`, `find_connections`, `get_tunnels`, `get_insights`, and `run_metabolism`.

**Available MCP Resources (4):** `cos://wakeup`, `cos://stats`, `cos://tunnels`, and `cos://insights`.

You can also connect over HTTP JSON-RPC 2.0 at `POST http://127.0.0.1:8000/api/mcp`.

---

## 🧪 Testing

```bash
cd cos-engine
cargo test
```

---

## 🗺️ Roadmap

- [x] Full Rust rewrite (`cos-engine`) with single-binary zero-infra footprint
- [x] SQLite WAL + FTS5 single source of truth & bi-temporal edges
- [x] Fixed NPMI tunnel discovery & coherence ($\kappa$) math
- [x] Hybrid FTS5 + spreading-activation retrieval (RRF) with real citations
- [x] Unified multi-provider LLM router (including local Ollama)
- [x] Native MCP JSON-RPC 2.0 endpoint
- [ ] Optional local ONNX embeddings (`fastembed` + `sqlite-vec`) behind a Cargo feature flag
- [ ] Optional `gliner` ONNX NER extraction mode
- [ ] Stdio transport (`cos-engine --mcp`) for direct desktop agent integration
- [ ] Full 3D graph inspector wiring with click-to-explore neighborhoods

---

## 🤝 Contributing

Contributions of all sizes are welcome! Whether it's a new document parser, better relation extractors, frontend polish, or documentation improvements:

1. **Fork** the repository
2. **Create a branch**: `git checkout -b feat/your-improvement`
3. **Run tests**: `cd cos-engine && cargo test`
4. **Commit & push** your changes
5. **Open a Pull Request** describing what you built and why

Found a bug or have an idea? [Open an issue](https://github.com/L0C4LH057/cognitive-os/issues) — and if Cognitive OS resonates with you, **give it a ⭐ on GitHub** to help others discover it!

---

## 📄 License

Licensed under the [MIT License](./LICENSE).
