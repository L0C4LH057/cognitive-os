"""
COS — Pydantic Schemas
Request and response models for all API endpoints.
These are what the frontend sends and receives.
"""

from pydantic import BaseModel, Field, EmailStr
from typing import Optional, List, Any, Dict
from datetime import datetime
from enum import Enum


# ─────────────────────────────────────────────
# SHARED ENUMS
# ─────────────────────────────────────────────

class Domain(str, Enum):
    goals     = "goals"
    finance   = "finance"
    projects  = "projects"
    people    = "people"
    personal  = "personal"
    knowledge = "knowledge"
    mixed     = "mixed"


class InsightTypeEnum(str, Enum):
    connection = "connection"
    evolution  = "evolution"
    pattern    = "pattern"
    tension    = "tension"
    momentum   = "momentum"


class NodeType(str, Enum):
    wing   = "wing"
    room   = "room"
    tunnel = "tunnel"


class IngestionStatusEnum(str, Enum):
    queued      = "queued"
    reading     = "reading"
    classifying = "classifying"
    extracting  = "extracting"
    connecting  = "connecting"
    done        = "done"
    failed      = "failed"


# ─────────────────────────────────────────────
# AUTH
# ─────────────────────────────────────────────

class AuthRequest(BaseModel):
    token: str = Field(..., description="Supabase JWT token")


class AuthResponse(BaseModel):
    user_id: str
    email: str
    display_name: Optional[str]
    onboarding_done: bool
    brain_age_days: int


# ─────────────────────────────────────────────
# USER / ONBOARDING
# ─────────────────────────────────────────────

class OnboardingRequest(BaseModel):
    display_name: str = Field(..., min_length=1, max_length=100)
    active_domains: List[Domain]
    timezone: Optional[str] = "UTC"


class UserSettingsUpdate(BaseModel):
    display_name: Optional[str]
    timezone: Optional[str]
    active_domains: Optional[List[Domain]]
    auto_classify: Optional[bool] = True
    confidence_threshold: Optional[float] = Field(None, ge=0.0, le=1.0)
    weekly_digest_enabled: Optional[bool] = True
    new_connection_alerts: Optional[bool] = True


# ─────────────────────────────────────────────
# INGESTION
# ─────────────────────────────────────────────

class IngestionStatusResponse(BaseModel):
    file_id: str
    status: IngestionStatusEnum
    domain: Optional[Domain]
    classification_confidence: Optional[float]
    fact_count: int = 0
    node_count: int = 0
    edge_count: int = 0
    tunnel_count: int = 0
    error: Optional[str]
    processed_at: Optional[datetime]


class FileHistoryItem(BaseModel):
    id: str
    filename: str
    domain: Optional[Domain]
    status: IngestionStatusEnum
    fact_count: int
    node_count: int
    size_bytes: Optional[int]
    created_at: datetime


class URLIngestRequest(BaseModel):
    url: str = Field(..., description="URL to ingest (web page, Google Doc, etc.)")


class TextIngestRequest(BaseModel):
    text: str = Field(..., min_length=10, description="Raw text to ingest as a note")
    domain: Optional[Domain] = None
    title: Optional[str] = None


# ─────────────────────────────────────────────
# GRAPH
# ─────────────────────────────────────────────

class NodeSchema(BaseModel):
    id: str
    label: str
    type: NodeType
    domain: str
    description: Optional[str] = ""
    confidence: float = 0.7
    born_at: Optional[str]
    updated_at: Optional[str]
    source_ids: List[str] = []
    fact_count: int = 0

    # 3D positioning (computed by force layout on frontend)
    x3: Optional[float] = None
    y3: Optional[float] = None
    z3: Optional[float] = None


class EdgeSchema(BaseModel):
    source: str
    target: str
    relation: str
    weight: float = 0.5
    edge_type: str = "semantic"   # semantic | tunnel


class GraphResponse(BaseModel):
    nodes: List[NodeSchema]
    edges: List[EdgeSchema]
    stats: Dict[str, Any]


class TimelineFrame(BaseModel):
    month: str                       # "2024-03"
    new_node_ids: List[str]
    total_node_count: int
    cumulative_node_ids: List[str]


class TimelineResponse(BaseModel):
    frames: List[TimelineFrame]


class TunnelSchema(BaseModel):
    source_id: str
    source_domain: str
    source_label: str
    target_id: str
    target_domain: str
    target_label: str
    mutual_information: float
    shared_sources: int


class GraphStatsResponse(BaseModel):
    nodes: int
    edges: int
    tunnels: int
    kappa: float                     # coherence metric 0-1
    dissipation: float               # semantic drift warning signal
    domain_distribution: Dict[str, int]
    semantic_entropy: float


class NodeNeighborhoodResponse(BaseModel):
    center_node: Optional[NodeSchema]
    neighbors: List[NodeSchema]
    edges: List[EdgeSchema]


# ─────────────────────────────────────────────
# INSIGHTS
# ─────────────────────────────────────────────

class InsightSchema(BaseModel):
    id: str
    type: InsightTypeEnum
    title: str
    body: str
    primary_domain: Optional[Domain]
    secondary_domain: Optional[Domain]
    node_ids: List[str] = []
    source_file_ids: List[str] = []
    confidence: float
    is_pinned: bool = False
    is_new: bool = True
    created_at: datetime


class InsightFeedResponse(BaseModel):
    insights: List[InsightSchema]
    total: int
    has_more: bool


class WeeklyDigestResponse(BaseModel):
    summary: str
    new_nodes: int
    new_tunnels: int
    domains_active: List[str]
    total_nodes: int
    total_connections: int
    total_tunnels: int


# ─────────────────────────────────────────────
# CONVERSATION
# ─────────────────────────────────────────────

class MessageRequest(BaseModel):
    message: str = Field(..., min_length=1, max_length=4000)
    session_id: Optional[str] = None
    history: Optional[List[Dict[str, str]]] = []  # [{role, content}]


class ConversationSessionSchema(BaseModel):
    id: str
    title: Optional[str]
    created_at: datetime
    updated_at: Optional[datetime]
    message_count: int = 0


class MessageSchema(BaseModel):
    id: str
    role: str    # user | assistant
    content: str
    node_refs: List[str] = []
    created_at: datetime


# ─────────────────────────────────────────────
# DOMAIN DEEP DIVE
# ─────────────────────────────────────────────

class DomainSummaryResponse(BaseModel):
    domain: str
    node_count: int
    ai_summary: Optional[str]
    nodes: List[NodeSchema]
    cross_domain_connections: List[EdgeSchema]
    insights_count: int = 0


# ─────────────────────────────────────────────
# METABOLISM
# ─────────────────────────────────────────────

class MetabolismPassRequest(BaseModel):
    pass_type: str = Field(..., pattern="^(lint|resurface|red_team|horizon|decay)$")


class MetabolismResultResponse(BaseModel):
    pass_type: str
    kappa_before: float
    kappa_after: float
    delta_kappa: float
    nodes_checked: int
    facts_updated: int
    issues_found: int
    tunnels_found: int = 0
    duration_ms: int
    suggestions: Optional[List[Dict]] = None


# ─────────────────────────────────────────────
# MCP
# ─────────────────────────────────────────────

class MCPQueryRequest(BaseModel):
    query: str
    max_nodes: int = Field(10, ge=1, le=50)


class MCPQueryResponse(BaseModel):
    context: str
    node_ids: List[str]
    aaak_prompt: Optional[str] = None


class MCPToolDefinition(BaseModel):
    name: str
    description: str
    parameters: Dict[str, str]


class MCPToolsResponse(BaseModel):
    tools: List[MCPToolDefinition]
