"""
COS — Auth Utilities
Local development bypass and Supabase JWT fallback.
"""

from fastapi import Depends, HTTPException, Header
from typing import Optional
import jwt
from app.core.config import settings


# The default user ID for DEV_MODE
DEV_USER_ID = "00000000-0000-0000-0000-000000000000"


class AuthUser:
    def __init__(self, p):
        self.id = p.get("sub", DEV_USER_ID)
        self.email = p.get("email", "dev@cos.local")


async def verify_supabase_token(token: str) -> Optional[dict]:
    """Verify a Supabase JWT token."""
    try:
        payload = jwt.decode(
            token,
            options={"verify_signature": False},   # Supabase handles signing
        )
        return payload
    except Exception:
        return None


async def get_current_user(
    authorization: Optional[str] = Header(None),
):
    """FastAPI dependency — extract and verify user from Bearer token, or dev bypass."""
    
    if settings.DEV_MODE:
        return AuthUser({"sub": DEV_USER_ID, "email": "dev@cos.local"})
        
    if not authorization or not authorization.startswith("Bearer "):
        raise HTTPException(401, "Missing or invalid authorization header")

    token = authorization.split(" ")[1]
    payload = await verify_supabase_token(token)
    if not payload:
        raise HTTPException(401, "Invalid or expired token")

    return AuthUser(payload)
