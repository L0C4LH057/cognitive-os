# Cognitive OS — Roadmap & Task Tracker

## Strategic Roadmap (All 5 Initiatives)

### 1. Instant Plug-and-Play MCP Integration (`cos-engine mcp` + `cos-engine setup`)
> **Status**: Complete & verified (10/10 tests, live piped stdio check, `setup --dry-run`, `status`, `doctor`)
- [x] Refactor shared MCP JSON-RPC 2.0 core into `src/mcp/mod.rs` (single source of truth for HTTP + stdio)
- [x] Add `src/mcp/tools.rs` with expanded read + write + memory-lifecycle tools (`remember_note`, `query_knowledge_graph`, `get_domain_nodes`, `find_connections`, `get_tunnels`, `get_insights`, `get_graph_stats`, `run_metabolism`, `get_wakeup_context`)
- [x] Add `src/mcp/stdio.rs` implementing newline-delimited JSON-RPC 2.0 over stdin/stdout (notifications, `ping`, `initialize`, `tools/list`, `tools/call`, `resources/list`, `resources/read`, stderr-only logging)
- [x] Add `src/cli.rs` supporting `serve` (default), `mcp` (stdio mode), `setup` (auto-configures Claude Code, Cursor, Antigravity, Codex), `status`, and `doctor`
- [x] Update `src/api/mcp.rs` to delegate cleanly to the shared `src/mcp` core
- [x] Add `--dry-run` and non-destructive JSON/TOML config merging (with backup before write) in `src/setup.rs`
- [x] Test stdio MCP end-to-end (protocol handshake, notifications, read/write round-trip, stdout cleanliness, `setup --dry-run`)
- [x] Update `README.md` with one-command setup snippets for Claude Code, Cursor, Antigravity, and Codex

### 2. True Semantic Search (Optional Cargo Feature `--features embeddings`)
- [ ] Add optional `fastembed` (ONNX local embeddings) + `sqlite-vec` behind Cargo feature flag
- [ ] Store chunk/node embeddings in SQLite without bloating the default 11 MB binary
- [ ] Fuse FTS5 BM25 + vector KNN + spreading activation in `src/intelligence/retrieval.rs` via RRF
- [ ] Add feature-gated tests & benchmarks

### 3. Fact Extraction & Bi-Temporal Reconciliation
- [ ] Implement atomic reconciliation (`ADD / UPDATE / INVALIDATE / NOOP`) during ingestion
- [ ] Auto-close `valid_until` on superseded singular facts/edges before writing new values
- [ ] Optional local zero-shot NER (`--features gliner`) via ONNX
- [ ] Optional audio/image OCR ingestion behind clean parser trait

### 4. Live Frontend Views & Verification
- [ ] Connect `BrainScene.tsx` to live `/api/graph/full`, `/api/graph/node/:id/neighborhood`, and `/api/graph/timeline`
- [ ] Add node inspection panel and working timeline scrubber
- [ ] Add Settings / Metabolism panel to trigger `lint`/`decay`/`resurface`/`horizon`/`red_team` and display live `kappa`
- [ ] Run `npm install && npm run build` and verify zero TypeScript/build errors

### 5. Open-Source Polish & Release Engineering
- [x] Add GitHub Actions CI (`cargo test`, `cargo clippy`, `npm run build`)
- [x] Add release workflow building prebuilt Linux/macOS/Windows binaries
- [ ] Remove legacy clutter (`cos-backend.tar.gz`, `new_uvicorn.log`, and eventually archive `cos-backend/`)
- [ ] Add short demo GIF / screenshots to `README.md`
