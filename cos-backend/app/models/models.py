"""
COS — SQLite Models
All relational data: users, files, ingestion jobs, insights, facts.
"""

from sqlalchemy import (
    Column, String, Text, Float, Integer, Boolean,
    DateTime, JSON, ForeignKey, Index
)
from sqlalchemy.orm import relationship
from sqlalchemy.sql import func
import uuid
import enum

from app.core.database import Base


class DomainEnum(str, enum.Enum):
    goals    = "goals"
    finance  = "finance"
    projects = "projects"
    people   = "people"
    personal = "personal"
    knowledge = "knowledge"
    mixed    = "mixed"


class IngestionStatus(str, enum.Enum):
    queued      = "queued"
    reading     = "reading"
    classifying = "classifying"
    extracting  = "extracting"
    connecting  = "connecting"
    done        = "done"
    failed      = "failed"


class InsightType(str, enum.Enum):
    connection = "connection"
    evolution  = "evolution"
    pattern    = "pattern"
    tension    = "tension"
    momentum   = "momentum"


def generate_uuid():
    return str(uuid.uuid4())


# ─────────────────────────────────────────────
class User(Base):
    __tablename__ = "users"

    id            = Column(String(36), primary_key=True, default=generate_uuid)
    email         = Column(String(255), unique=True, nullable=False, index=True)
    display_name  = Column(String(100))
    avatar_url    = Column(String(500))
    timezone      = Column(String(50), default="UTC")
    active_domains = Column(JSON, default=list)
    brain_age_days = Column(Integer, default=0)
    onboarding_done = Column(Boolean, default=False)
    settings      = Column(JSON, default=dict)    # user prefs
    created_at    = Column(DateTime(timezone=True), server_default=func.now())
    updated_at    = Column(DateTime(timezone=True), onupdate=func.now())

    files         = relationship("SourceFile", back_populates="user", lazy="dynamic")
    insights      = relationship("Insight", back_populates="user", lazy="dynamic")
    facts         = relationship("ExtractedFact", back_populates="user", lazy="dynamic")


# ─────────────────────────────────────────────
class SourceFile(Base):
    """
    Every file the user has ever uploaded.
    These are the immutable Drawers in the MemPalace.
    Raw content is NEVER deleted.
    """
    __tablename__ = "source_files"
    __table_args__ = (Index("ix_source_files_user_domain", "user_id", "domain"),)

    id           = Column(String(36), primary_key=True, default=generate_uuid)
    user_id      = Column(String(36), ForeignKey("users.id"), nullable=False)
    filename     = Column(String(500), nullable=False)
    original_name = Column(String(500))
    file_type    = Column(String(50))          # pdf, docx, xlsx, mp3, jpg, txt…
    mime_type    = Column(String(100))
    size_bytes   = Column(Integer)
    r2_key       = Column(String(1000))        # Local storage path or R2 key
    r2_url       = Column(String(2000))

    domain       = Column(String(50))          # Stored as string in SQLite
    classification_confidence = Column(Float, default=0.0)
    status       = Column(String(50), default=IngestionStatus.queued.value)
    error_message = Column(Text)

    # Extraction results
    fact_count   = Column(Integer, default=0)
    node_count   = Column(Integer, default=0)
    edge_count   = Column(Integer, default=0)
    tunnel_count = Column(Integer, default=0)
    extracted_text_preview = Column(Text)      # first 500 chars

    # Metadata
    doc_date     = Column(DateTime(timezone=True))  # date of the document itself
    language     = Column(String(10), default="en")
    page_count   = Column(Integer)

    created_at   = Column(DateTime(timezone=True), server_default=func.now())
    processed_at = Column(DateTime(timezone=True))

    user         = relationship("User", back_populates="files")
    facts        = relationship("ExtractedFact", back_populates="source_file")


# ─────────────────────────────────────────────
class ExtractedFact(Base):
    """
    A single fact extracted from a source file.
    Represented as a semantic triple: head → relation → tail.
    This is the atomic unit of the knowledge graph.
    """
    __tablename__ = "extracted_facts"
    __table_args__ = (
        Index("ix_facts_user_domain", "user_id", "domain"),
        Index("ix_facts_head_entity", "head_entity"),
    )

    id            = Column(String(36), primary_key=True, default=generate_uuid)
    user_id       = Column(String(36), ForeignKey("users.id"), nullable=False)
    source_file_id = Column(String(36), ForeignKey("source_files.id"))

    # Triple
    head_entity   = Column(String(500), nullable=False)   # e.g. "Q3 salary"
    head_node_id  = Column(String(200))                   # graph node ID
    relation      = Column(String(200), nullable=False)   # e.g. "EARNED_IN"
    tail_entity   = Column(String(500), nullable=False)   # e.g. "2024"
    tail_node_id  = Column(String(200))

    domain        = Column(String(50))
    confidence    = Column(Float, default=0.7)
    is_temporal   = Column(Boolean, default=False)
    valid_from    = Column(DateTime(timezone=True))
    valid_until   = Column(DateTime(timezone=True))
    is_atemporal  = Column(Boolean, default=False)        # e.g. birth date

    # Decay tracking
    last_verified = Column(DateTime(timezone=True), server_default=func.now())
    decay_rate    = Column(Float, default=0.02)
    is_stale      = Column(Boolean, default=False)

    source_text   = Column(Text)    # verbatim sentence the fact came from
    extraction_method = Column(String(50))  # spacy, llm, regex

    created_at    = Column(DateTime(timezone=True), server_default=func.now())

    user          = relationship("User", back_populates="facts")
    source_file   = relationship("SourceFile", back_populates="facts")


# ─────────────────────────────────────────────
class Insight(Base):
    """
    A surfaced insight — a meaningful connection, pattern, or
    evolution discovered by the COS intelligence engine.
    These are the cards shown in the Life Mirror home feed.
    """
    __tablename__ = "insights"
    __table_args__ = (Index("ix_insights_user_type", "user_id", "insight_type"),)

    id            = Column(String(36), primary_key=True, default=generate_uuid)
    user_id       = Column(String(36), ForeignKey("users.id"), nullable=False)

    insight_type  = Column(String(50), nullable=False)
    title         = Column(String(500))
    body          = Column(Text, nullable=False)   # human-readable insight text

    # Domains involved (can be cross-domain)
    primary_domain   = Column(String(50))
    secondary_domain = Column(String(50))

    # Evidence — which nodes produced this insight
    node_ids      = Column(JSON, default=list)
    source_file_ids = Column(JSON, default=list)
    evidence_facts  = Column(JSON, default=list)  # list of fact snippets

    # User interaction
    is_pinned     = Column(Boolean, default=False)
    is_dismissed  = Column(Boolean, default=False)
    user_rating   = Column(Integer)    # 1-5 if user rates it

    confidence    = Column(Float, default=0.7)
    is_new        = Column(Boolean, default=True)

    created_at    = Column(DateTime(timezone=True), server_default=func.now())
    expires_at    = Column(DateTime(timezone=True))

    user          = relationship("User", back_populates="insights")


# ─────────────────────────────────────────────
class ConversationSession(Base):
    """A single conversation session between user and COS."""
    __tablename__ = "conversation_sessions"

    id          = Column(String(36), primary_key=True, default=generate_uuid)
    user_id     = Column(String(36), ForeignKey("users.id"), nullable=False)
    title       = Column(String(500))
    context_node_ids = Column(JSON, default=list)
    created_at  = Column(DateTime(timezone=True), server_default=func.now())
    updated_at  = Column(DateTime(timezone=True), onupdate=func.now())

    messages    = relationship("ConversationMessage", back_populates="session",
                               order_by="ConversationMessage.created_at")


class ConversationMessage(Base):
    __tablename__ = "conversation_messages"

    id          = Column(String(36), primary_key=True, default=generate_uuid)
    session_id  = Column(String(36), ForeignKey("conversation_sessions.id"))
    role        = Column(String(20), nullable=False)   # user / assistant
    content     = Column(Text, nullable=False)
    node_refs   = Column(JSON, default=list)  # nodes cited in response
    token_count = Column(Integer)
    created_at  = Column(DateTime(timezone=True), server_default=func.now())

    session     = relationship("ConversationSession", back_populates="messages")


# ─────────────────────────────────────────────
class MetabolismLog(Base):
    """Audit log for all metabolism passes on the graph."""
    __tablename__ = "metabolism_logs"

    id          = Column(String(36), primary_key=True, default=generate_uuid)
    user_id     = Column(String(36), ForeignKey("users.id"), nullable=False)
    pass_type   = Column(String(50))   # lint, resurface, red_team, horizon, decay
    nodes_checked = Column(Integer, default=0)
    facts_updated = Column(Integer, default=0)
    issues_found  = Column(Integer, default=0)
    tunnels_found = Column(Integer, default=0)
    kappa_before  = Column(Float)
    kappa_after   = Column(Float)
    duration_ms   = Column(Integer)
    summary       = Column(JSON)
    created_at    = Column(DateTime(timezone=True), server_default=func.now())
