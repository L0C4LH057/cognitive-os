# COS — Cognitive Operating System · Backend

> Your life, compiled. The FastAPI + Neo4j + PostgreSQL brain engine.

---

## Architecture Overview

```
┌─────────────────────────────────────────────────────────┐
│                   Next.js Frontend                      │
│              (your existing implementation)             │
└──────────────────────┬──────────────────────────────────┘
                       │ HTTP / SSE streaming
┌──────────────────────▼──────────────────────────────────┐
│              FastAPI Application (port 8000)            │
│                                                         │
│  /api/auth        → Supabase JWT verification           │
│  /api/ingest      → File upload + background processing │
│  /api/graph       → Knowledge graph data + analytics    │
│  /api/insights    → Life Mirror feed                    │
│  /api/conversation→ Ask COS (streaming Claude)          │
│  /api/domains     → Domain deep-dives                   │
│  /api/metabolism  → Self-healing passes                 │
│  /api/mcp         → Technical users / agents            │
└────┬──────────┬──────────────┬───────────────┬──────────┘
     │          │              │               │
┌────▼────┐ ┌──▼──────┐ ┌────▼────┐ ┌────────▼────────┐
│ Celery  │ │Neo4j    │ │Postgres │ │ Cloudflare R2   │
│ Workers │ │Graph DB │ │Supabase │ │ File Storage    │
│ + Redis │ │(brain)  │ │(users)  │ │ (raw drawers)   │
└─────────┘ └─────────┘ └─────────┘ └─────────────────┘
```

## Service Responsibilities

| Service | What it owns |
|---------|-------------|
| **FastAPI** | API routing, auth, request validation |
| **Celery + Redis** | Async ingestion pipeline, scheduled metabolism passes |
| **Neo4j** | Knowledge graph: nodes, edges, tunnels, spreading activation |
| **PostgreSQL (Supabase)** | Users, source files, extracted facts, insights, conversations |
| **Cloudflare R2** | Raw uploaded files (immutable Drawers) |
| **Claude API** | Ambiguous classification, insight generation, conversation |
| **spaCy** | Fast NER + relation extraction (zero-LLM path) |
| **OpenAI Whisper** | Voice note transcription |

---

## Quick Start (Local Development)

### 1. Clone and configure
```bash
git clone <repo>
cd cos-backend
cp .env.example .env
# Fill in your API keys in .env
```

### 2. Start all services with Docker
```bash
docker-compose up -d
```

### 3. Run database migrations
```bash
alembic upgrade head
```

### 4. Seed the Neo4j graph
```bash
python scripts/seed_graph.py
```

### 5. Start the API (dev mode with hot reload)
```bash
uvicorn app.main:app --reload --port 8000
```

### 6. Start Celery workers (separate terminal)
```bash
celery -A app.workers.celery_app worker --loglevel=info --concurrency=4
```

### 7. Start Celery beat scheduler (separate terminal)
```bash
celery -A app.workers.celery_app beat --loglevel=info
```

---

## Key Design Decisions

### Zero-LLM Fast Path
80% of documents are classified and extracted using spaCy + regex patterns.
Claude API is only called when classification confidence < 0.8 (ambiguous docs)
and for insight generation / conversation. This keeps API costs low.

### Ingestion Flow
```
Upload → Celery queue → File parse → Domain classify →
NER extract → Entity link → Graph write → Tunnel discover → Insight queue
```
The upload endpoint returns immediately. Processing happens in background.
Frontend polls `/api/ingest/status/{file_id}` every 2 seconds.

### Knowledge Graph Structure (Neo4j)
```
(Node:Wing) -[RELATES]-> (Node:Room) -[RELATES]-> (Node:Room)
(Node:Room) -[TUNNEL]-> (Node:Tunnel) <-[TUNNEL]- (Node:Room)
```
Every node has: id, label, type, domain, confidence, born_at, user_id
Every edge has: relation, weight, edge_type, created_at

### AAAK Wake-up Prompt
Compressed world-state loaded at start of every conversation.
Format: `BRAIN[22n,28e,3t] | GOA:AI business,CyberNexus | FIN:Client revenue`
Target: < 200 tokens. Leaves > 95% context window for reasoning.

### Metabolism Schedule (Celery Beat)
- **2am UTC nightly** → Decay pass (confidence reduction for old facts)
- **3am UTC nightly** → Resurface pass (flag stale facts for revalidation)
- **Monday 7am UTC** → Weekly digest generation for all users

---

## API Reference

### Ingestion
| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/ingest/upload` | Upload any file |
| GET | `/api/ingest/status/{file_id}` | Poll processing status |
| GET | `/api/ingest/history` | All uploaded files |

### Graph
| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/graph/full` | Full graph (optionally filtered) |
| GET | `/api/graph/stats` | Brain stats + coherence metrics |
| GET | `/api/graph/node/{id}/neighborhood` | Node + neighbors |
| GET | `/api/graph/tunnels` | All discovered tunnels |
| GET | `/api/graph/timeline` | Monthly frames for timeline |

### Insights
| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/insights/feed` | Life Mirror home feed |
| POST | `/api/insights/{id}/pin` | Pin an insight |
| POST | `/api/insights/{id}/dismiss` | Dismiss an insight |

### Conversation
| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/conversation/message` | Stream a response (SSE) |
| GET | `/api/conversation/suggestions` | Suggested questions |

### Metabolism
| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/metabolism/run/{type}` | Trigger lint/decay/resurface/etc |
| GET | `/api/metabolism/coherence` | κ and Σ̇ metrics |

---

## Running Tests
```bash
pip install pytest pytest-asyncio
pytest tests/ -v
```

---

## Deployment (Railway)

```bash
# Install Railway CLI
npm install -g @railway/cli

# Login and link project
railway login
railway link

# Deploy
railway up

# Set environment variables
railway variables set ANTHROPIC_API_KEY=sk-ant-...
railway variables set NEO4J_URI=bolt://...
# (set all .env.example variables)
```

**Railway services to create:**
1. `cos-api` — this FastAPI app
2. `cos-worker` — Celery worker (same image, different command)
3. `cos-beat` — Celery beat (same image, different command)
4. `Redis` — Railway Redis plugin
5. PostgreSQL → use Supabase (external)
6. Neo4j → use Neo4j Aura (external free tier)

---

## Environment Variables

See `.env.example` for all required variables.

**Required for MVP:**
- `ANTHROPIC_API_KEY` — Claude API
- `DATABASE_URL` — Supabase PostgreSQL connection string
- `NEO4J_URI`, `NEO4J_USER`, `NEO4J_PASSWORD` — Neo4j Aura
- `REDIS_URL` — Redis connection
- `SUPABASE_URL`, `SUPABASE_ANON_KEY` — for auth verification

**Required for full features:**
- `OPENAI_API_KEY` — Whisper transcription for voice notes
- `R2_*` variables — Cloudflare R2 file storage

---

## Project Structure

```
cos-backend/
├── app/
│   ├── main.py                    # FastAPI app entry point
│   ├── api/
│   │   └── routes/
│   │       └── __init__.py        # All route handlers
│   ├── core/
│   │   ├── config.py              # Settings (pydantic-settings)
│   │   ├── database.py            # PostgreSQL async connection
│   │   └── graph_db.py            # Neo4j + all graph operations
│   ├── models/
│   │   └── models.py              # SQLAlchemy ORM models
│   ├── schemas/
│   │   └── schemas.py             # Pydantic request/response schemas
│   ├── services/
│   │   ├── ingestion/
│   │   │   └── pipeline.py        # Full ingestion pipeline
│   │   ├── intelligence/
│   │   │   ├── insight_engine.py  # Insight generation + AAAK
│   │   │   └── conversation.py    # Ask COS chat engine
│   │   └── metabolism/
│   │       └── metabolism.py      # Self-healing graph passes
│   ├── utils/
│   │   ├── auth.py                # Supabase JWT verification
│   │   └── storage.py             # Cloudflare R2 operations
│   └── workers/
│       ├── celery_app.py          # Celery + beat configuration
│       └── tasks.py               # Task definitions
├── tests/
│   └── test_backend.py            # Full test suite
├── scripts/
│   └── seed_graph.py              # Neo4j first-boot setup
├── alembic/
│   └── env.py                     # Database migrations
├── Dockerfile
├── docker-compose.yml
├── requirements.txt
└── .env.example
```
# cognitive-os
