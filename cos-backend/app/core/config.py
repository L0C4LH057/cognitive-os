"""
COS — Core Configuration
All environment-driven settings. Lightweight local stack.
"""

from pydantic_settings import BaseSettings
from typing import List
from functools import lru_cache
from pathlib import Path


class Settings(BaseSettings):
    # App
    APP_NAME: str = "COS — Cognitive Operating System"
    ENV: str = "development"
    DEV_MODE: bool = True          # Auto-login, no auth required
    SECRET_KEY: str = "change-me-in-production"
    DEBUG: bool = False

    # Data directory — all persistent state lives here
    DATA_DIR: str = "data"

    # CORS
    ALLOWED_ORIGINS: List[str] = [
        "http://localhost:3000",
        "http://localhost:3001",
        "https://yourcosapp.com",
    ]

    # Database — SQLite (no server needed)
    DATABASE_URL: str = "sqlite+aiosqlite:///data/cos.db"

    # Graph — NetworkX + JSON persistence (no Neo4j needed)
    GRAPH_FILE: str = "data/graph.json"

    # ═══════════════════════════════════════════
    # LLM PROVIDERS (set whichever keys you have)
    # Priority: Anthropic > Gemini > DeepSeek > Moonshot > OpenAI
    # ═══════════════════════════════════════════

    # Anthropic (Claude)
    ANTHROPIC_API_KEY: str = ""
    ANTHROPIC_MODEL: str = "claude-sonnet-4-20250514"

    # Google Gemini
    GEMINI_API_KEY: str = ""
    GEMINI_MODEL: str = "gemini-2.5-flash"

    # DeepSeek
    DEEPSEEK_API_KEY: str = ""
    DEEPSEEK_MODEL: str = "deepseek-chat"

    # Moonshot (Kimi)
    MOONSHOT_API_KEY: str = ""
    MOONSHOT_MODEL: str = "moonshot-v1-8k"

    # OpenAI
    OPENAI_API_KEY: str = ""
    OPENAI_MODEL: str = "gpt-4o-mini"

    # General LLM settings
    LLM_MAX_TOKENS: int = 4096
    LLM_TEMPERATURE: float = 0.3

    # Graph engine settings
    SPREADING_ACTIVATION_MAX_DEPTH: int = 4
    SPREADING_ACTIVATION_DECAY: float = 0.6
    MUTUAL_INFO_THRESHOLD: float = 0.15
    TUNNEL_DISCOVERY_THRESHOLD: float = 0.65
    CONFIDENCE_DECAY_RATE: float = 0.02    # per day for unverified facts
    SEMANTIC_TEMPERATURE: float = 0.3      # Θ in dissipation equation

    # Ingestion settings
    MAX_FILE_SIZE_MB: int = 50
    ZERO_LLM_CONFIDENCE_THRESHOLD: float = 0.8
    AAAK_COMPRESSION_TARGET: int = 200     # tokens for wake-up prompt

    class Config:
        env_file = ".env"
        case_sensitive = True


@lru_cache()
def get_settings() -> Settings:
    return Settings()


settings = get_settings()
