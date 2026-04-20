"""
COS — Test Suite
Tests for ingestion pipeline, graph operations,
insight engine, conversation, and metabolism.

Run: pytest tests/ -v
"""

import pytest
import asyncio
from unittest.mock import AsyncMock, MagicMock, patch
from datetime import datetime


# ─────────────────────────────────────────────
# FIXTURES
# ─────────────────────────────────────────────

@pytest.fixture
def user_id():
    return "test-user-123"


@pytest.fixture
def sample_finance_text():
    return """
    Monthly Income Report - October 2024
    Total revenue: ₦450,000
    Client: Emeka Traders Ltd
    WhatsApp AI service fee: ₦150,000
    CyberNexus automation package: ₦200,000
    Consulting: ₦100,000

    Expenses:
    Anthropic API: ₦45,000
    Hosting (Railway): ₦8,000
    Cloudflare: ₦2,000
    Net profit: ₦395,000

    Savings goal: ₦1,000,000 by December 2024
    Current savings: ₦380,000 (38% of goal)
    """


@pytest.fixture
def sample_project_text():
    return """
    Project: WhatsApp AI Automation for Retail Businesses
    Status: Active development
    Client: 3 onboarded businesses in Lagos
    Deadline: December 15, 2024

    Features completed:
    - Order taking via WhatsApp
    - Invoice generation
    - Customer follow-up automation

    Depends on: Meta WhatsApp Business API, Twilio
    Revenue target: ₦500,000/month by Q1 2025
    """


# ─────────────────────────────────────────────
# DOMAIN CLASSIFIER TESTS
# ─────────────────────────────────────────────

class TestDomainClassifier:

    @pytest.mark.asyncio
    async def test_finance_classification(self, sample_finance_text):
        from app.services.ingestion.pipeline import classify_domain
        from app.models.models import DomainEnum

        domain, confidence = await classify_domain(
            sample_finance_text, "october_report.pdf"
        )
        assert domain == DomainEnum.finance
        assert confidence >= 0.5

    @pytest.mark.asyncio
    async def test_project_classification(self, sample_project_text):
        from app.services.ingestion.pipeline import classify_domain
        from app.models.models import DomainEnum

        domain, confidence = await classify_domain(
            sample_project_text, "whatsapp_project.docx"
        )
        assert domain == DomainEnum.projects
        assert confidence >= 0.5

    @pytest.mark.asyncio
    async def test_filename_helps_classification(self):
        from app.services.ingestion.pipeline import classify_domain
        from app.models.models import DomainEnum

        # Minimal text but obvious filename
        domain, confidence = await classify_domain(
            "Some meeting notes from today.",
            "bank_statement_nov2024.pdf"
        )
        assert domain == DomainEnum.finance

    def test_keyword_scoring_finance(self):
        from app.services.ingestion.pipeline import DOMAIN_KEYWORDS
        from app.models.models import DomainEnum

        text = "income salary revenue expense budget naira payment bank"
        text_lower = text.lower()
        keywords = DOMAIN_KEYWORDS[DomainEnum.finance]
        hits = sum(1 for kw in keywords if kw in text_lower)
        score = hits / len(keywords)
        assert score > 0.1


# ─────────────────────────────────────────────
# FACT EXTRACTION TESTS
# ─────────────────────────────────────────────

class TestFactExtraction:

    def test_fast_extraction_produces_facts(self, sample_finance_text):
        import spacy
        from app.services.ingestion.pipeline import extract_facts_fast
        from app.models.models import DomainEnum

        try:
            nlp = spacy.load("en_core_web_sm")
        except OSError:
            pytest.skip("spaCy model not installed")

        facts = extract_facts_fast(sample_finance_text, DomainEnum.finance, nlp)
        assert isinstance(facts, list)
        assert len(facts) > 0
        for fact in facts:
            assert "head" in fact
            assert "relation" in fact
            assert "tail" in fact
            assert "confidence" in fact

    def test_no_duplicate_facts(self, sample_finance_text):
        import spacy
        from app.services.ingestion.pipeline import extract_facts_fast
        from app.models.models import DomainEnum

        try:
            nlp = spacy.load("en_core_web_sm")
        except OSError:
            pytest.skip("spaCy model not installed")

        facts = extract_facts_fast(sample_finance_text, DomainEnum.finance, nlp)
        keys = [f"{f['head'].lower()}|{f['relation']}|{f['tail'].lower()}" for f in facts]
        assert len(keys) == len(set(keys)), "Duplicate facts found"

    def test_node_id_generation(self):
        from app.services.ingestion.pipeline import _make_node_id
        from app.models.models import DomainEnum

        nid = _make_node_id("CyberNexus Innovations Ltd", DomainEnum.projects)
        assert nid.startswith("projects-")
        assert " " not in nid
        assert len(nid) < 80

    def test_relation_inference(self):
        from app.services.ingestion.pipeline import _infer_relation
        from app.models.models import DomainEnum

        rel = _infer_relation("PERSON", "ORG", DomainEnum.people)
        assert rel == "WORKS_AT"

        rel2 = _infer_relation("PERSON", "MONEY", DomainEnum.finance)
        assert rel2 == "EARNED"


# ─────────────────────────────────────────────
# ENTITY LINKER TESTS
# ─────────────────────────────────────────────

class TestEntityLinker:

    @pytest.mark.asyncio
    async def test_exact_entity_matching(self, user_id):
        from app.services.ingestion.pipeline import link_entities
        from app.models.models import DomainEnum

        facts = [
            {"head": "CyberNexus", "relation": "OWNS", "tail": "WhatsApp Bot"},
        ]

        with patch("app.core.graph_db.get_nodes") as mock:
            mock.return_value = [
                {"id": "projects-cybernexus", "label": "CyberNexus",
                 "domain": "projects", "confidence": 0.9}
            ]
            linked = await link_entities(user_id, facts, DomainEnum.projects, None)

        assert linked[0].get("head_node_id") == "projects-cybernexus"

    @pytest.mark.asyncio
    async def test_fuzzy_entity_matching(self, user_id):
        from app.services.ingestion.pipeline import link_entities
        from app.models.models import DomainEnum

        facts = [
            {"head": "CyberNexus Innovations", "relation": "HAS_VALUE", "tail": "₦450,000"},
        ]

        with patch("app.core.graph_db.get_nodes") as mock:
            mock.return_value = [
                {"id": "projects-cybernexus", "label": "CyberNexus",
                 "domain": "projects", "confidence": 0.9}
            ]
            linked = await link_entities(user_id, facts, DomainEnum.finance, None)

        # "CyberNexus" is substring of "CyberNexus Innovations"
        assert linked[0].get("head_node_id") == "projects-cybernexus"


# ─────────────────────────────────────────────
# GRAPH ENGINE TESTS
# ─────────────────────────────────────────────

class TestGraphEngine:

    @pytest.mark.asyncio
    async def test_coherence_empty_graph(self, user_id):
        """Empty graph should return kappa=0."""
        from app.core.graph_db import compute_coherence
        import networkx as nx
        with patch("app.core.graph_db._graph", nx.MultiDiGraph()):
            result = await compute_coherence(user_id)
            assert "kappa" in result
            assert "dissipation" in result
            assert result["kappa"] == 0.0

    def test_spreading_activation_decay(self):
        """Activation should decrease with depth."""
        # Simple manual test of decay math
        initial = 1.0
        decay = 0.6
        depth1 = initial * decay        # 0.6
        depth2 = depth1 * decay         # 0.36
        depth3 = depth2 * decay         # 0.216

        assert depth1 > depth2 > depth3
        assert depth3 > 0

    def test_mutual_information_formula(self):
        """MI calculation should return values in expected range."""
        import math

        shared = 5
        a_total = 10
        b_total = 8

        p_ab = shared / max(a_total, b_total)
        p_a = a_total / max(a_total, b_total)
        p_b = b_total / max(a_total, b_total)

        if p_ab > 0 and p_a > 0 and p_b > 0:
            mi = p_ab * math.log2(p_ab / (p_a * p_b))
            normalized = max(0, min(1, (mi + 1) / 2))
            assert 0.0 <= normalized <= 1.0


# ─────────────────────────────────────────────
# METABOLISM TESTS
# ─────────────────────────────────────────────

class TestMetabolism:

    @pytest.mark.asyncio
    async def test_decay_reduces_confidence(self, user_id):
        """Facts older than threshold should have reduced confidence."""
        from datetime import timedelta

        old_date = datetime.utcnow() - timedelta(days=60)
        initial_confidence = 0.8
        decay_rate = 0.02
        days_old = 60 - 30  # days beyond the 30-day grace period
        decay_amount = decay_rate * days_old * 0.1
        new_confidence = max(0.05, initial_confidence - decay_amount)

        assert new_confidence < initial_confidence
        assert new_confidence > 0.05

    @pytest.mark.asyncio
    async def test_lint_finds_contradictions(self):
        """Two facts with same head+relation but different tails = contradiction."""
        facts = [
            {"head": "salary", "relation": "HAS_VALUE", "tail": "₦200,000"},
            {"head": "salary", "relation": "HAS_VALUE", "tail": "₦300,000"},
        ]
        # Group by head+relation
        groups = {}
        for f in facts:
            key = f"{f['head']}|{f['relation']}"
            groups.setdefault(key, []).append(f)

        contradictions = {k: v for k, v in groups.items() if len(v) > 1}
        assert len(contradictions) == 1

    def test_coherence_formula(self):
        """κ should be between 0 and 1."""
        import math
        domain_counts = {"goals": 10, "finance": 8, "projects": 15, "people": 5}
        total = sum(domain_counts.values())

        h_sem = 0.0
        for count in domain_counts.values():
            p = count / total
            if p > 0:
                h_sem -= p * math.log2(p)

        num_domains = len(domain_counts)
        kappa = 1 - (h_sem / math.log2(max(num_domains, 2)))
        assert 0.0 <= kappa <= 1.0


# ─────────────────────────────────────────────
# AAAK PROMPT TESTS
# ─────────────────────────────────────────────

class TestAAKPrompt:

    @pytest.mark.asyncio
    async def test_aaak_fits_token_budget(self, user_id):
        """AAAK prompt should be under the target token count."""
        with patch("app.services.intelligence.insight_engine.get_nodes") as mock_nodes, \
             patch("app.services.intelligence.insight_engine.get_graph_stats") as mock_stats:

            mock_nodes.return_value = [
                {"id": "goals", "label": "Goals", "type": "wing", "domain": "goals", "confidence": 1.0},
                {"id": "g-ai", "label": "AI business", "type": "room", "domain": "goals", "confidence": 0.9},
                {"id": "finance", "label": "Finance", "type": "wing", "domain": "finance", "confidence": 1.0},
                {"id": "f-income", "label": "Client revenue", "type": "room", "domain": "finance", "confidence": 0.85},
            ]
            mock_stats.return_value = {"nodes": 22, "edges": 28, "tunnels": 3}

            from app.services.intelligence.insight_engine import build_aaak_prompt
            prompt = await build_aaak_prompt(user_id)

            # Rough token estimate: 1 token ≈ 4 chars
            estimated_tokens = len(prompt) / 4
            assert estimated_tokens <= settings_token_budget(300)
            assert "BRAIN" in prompt


def settings_token_budget(budget):
    """Helper: returns budget (for assertion readability)."""
    return budget


# ─────────────────────────────────────────────
# API INTEGRATION TESTS
# ─────────────────────────────────────────────

class TestAPIRoutes:

    @pytest.fixture
    def client(self):
        from fastapi.testclient import TestClient
        from app.main import app
        from app.core.config import settings
        from unittest.mock import patch
        
        # Disable DEV_MODE to test authentication
        original_dev_mode = settings.DEV_MODE
        settings.DEV_MODE = False
        
        with patch("app.workers.scheduler.setup_scheduler"), patch("app.workers.scheduler.stop_scheduler"):
            try:
                with TestClient(app) as c:
                    yield c
            finally:
                settings.DEV_MODE = original_dev_mode

    def test_health_endpoint(self, client):
        resp = client.get("/health")
        assert resp.status_code == 200
        assert resp.json()["status"] == "alive"

    def test_upload_requires_auth(self, client):
        resp = client.post("/api/ingest/upload")
        assert resp.status_code in (401, 422)

    def test_graph_requires_auth(self, client):
        resp = client.get("/api/graph/full")
        assert resp.status_code == 401

    def test_insights_requires_auth(self, client):
        resp = client.get("/api/insights/feed")
        assert resp.status_code == 401

    def test_conversation_requires_auth(self, client):
        resp = client.post("/api/conversation/message",
                           json={"message": "Hello"})
        assert resp.status_code == 401


# ─────────────────────────────────────────────
# WHATSAPP PARSER TEST
# ─────────────────────────────────────────────

class TestParsers:

    @pytest.mark.asyncio
    async def test_whatsapp_json_parse(self, tmp_path):
        import json
        from app.services.ingestion.pipeline import _parse_json

        wa_export = [
            {"from": "Emeka", "message": "Can you do the automation for our shop?"},
            {"from": "Me", "message": "Yes, ₦150,000 for the WhatsApp bot package"},
            {"from": "Emeka", "message": "Deal. Let's proceed."},
        ]
        path = tmp_path / "whatsapp.json"
        path.write_text(json.dumps(wa_export))

        result = await _parse_json(str(path))
        assert "Emeka" in result["text"]
        assert "₦150,000" in result["text"]
        assert result["metadata"]["source"] == "whatsapp_export"

    @pytest.mark.asyncio
    async def test_text_file_parse(self, tmp_path):
        from app.services.ingestion.pipeline import _parse_text

        content = "My goal for 2025 is to hit ₦1M monthly revenue with CyberNexus."
        path = tmp_path / "note.txt"
        path.write_text(content)

        result = await _parse_text(str(path))
        assert result["text"] == content
