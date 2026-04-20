from fastapi import APIRouter, Depends, HTTPException
from pydantic import BaseModel
from sqlalchemy.ext.asyncio import AsyncSession
from app.core.database import get_db

auth = APIRouter()

class AuthRequest(BaseModel):
    token: str

@auth.post("/verify")
async def verify_token(
    req: AuthRequest,
    db: AsyncSession = Depends(get_db),
):
    from app.utils.auth import verify_supabase_token
    from app.models.models import User

    payload = await verify_supabase_token(req.token)
    if not payload:
        raise HTTPException(401, "Invalid token")

    user_id = payload["sub"]
    email = payload.get("email", "")

    user = await db.get(User, user_id)
    if not user:
        user = User(id=user_id, email=email)
        db.add(user)
        await db.commit()

    return {
        "user_id": str(user.id),
        "email": user.email,
        "display_name": user.display_name,
        "onboarding_done": user.onboarding_done,
        "brain_age_days": user.brain_age_days,
    }

# Provide "router" alias for backwards compatibility and app.main
router = auth
