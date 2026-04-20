import asyncio
from app.core.database import engine, Base, AsyncSessionLocal
from app.models.models import User
from app.utils.auth import DEV_USER_ID

async def init_dev_user():
    async with engine.begin() as conn:
        await conn.run_sync(Base.metadata.create_all)
    
    async with AsyncSessionLocal() as db:
        user = await db.get(User, DEV_USER_ID)
        if not user:
            print(f"Creating dev user {DEV_USER_ID}...")
            user = User(
                id=DEV_USER_ID,
                email="dev@cos.local",
                display_name="Dev User",
                onboarding_done=True
            )
            db.add(user)
            await db.commit()
            print("Dev user created.")
        else:
            print(f"Dev user {DEV_USER_ID} already exists.")

if __name__ == "__main__":
    asyncio.run(init_dev_user())
