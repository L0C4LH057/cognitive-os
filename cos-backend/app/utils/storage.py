"""
COS — Storage Utility
Local filesystem storage (replaces Cloudflare R2 for zero-infrastructure setup).
Files are saved to data/uploads/.
"""

import os
import shutil
from pathlib import Path
from typing import Optional

from app.core.config import settings

# Ensure upload directory exists
UPLOAD_DIR = Path(settings.DATA_DIR) / "uploads"
UPLOAD_DIR.mkdir(parents=True, exist_ok=True)


async def upload_to_r2(
    local_path: str,
    user_id: str,
    file_id: str,
    filename: str,
) -> str:
    """
    Move a file to local storage.
    Key format: users/{user_id}/files/{file_id}/{filename}
    Returns the key.
    """
    key = f"users/{user_id}/files/{file_id}/{filename}"
    target_path = UPLOAD_DIR / key
    
    # Ensure nested directories exist
    target_path.parent.mkdir(parents=True, exist_ok=True)
    
    # Move or copy the file
    shutil.copy2(local_path, target_path)
    
    return key


async def get_r2_download_url(r2_key: str, expires_in: int = 3600) -> str:
    """
    Return a local URL path to download the file via FastAPI static files route.
    """
    return f"/uploads/{r2_key}"


async def delete_from_r2(r2_key: str) -> bool:
    """Delete a file."""
    target_path = UPLOAD_DIR / r2_key
    if target_path.exists():
        target_path.unlink()
        return True
    return False


async def list_user_files(user_id: str) -> list:
    """List all files stored for a user."""
    user_dir = UPLOAD_DIR / "users" / user_id / "files"
    if not user_dir.exists():
        return []
        
    keys = []
    for path in user_dir.rglob("*"):
        if path.is_file():
            # Get relative path as key
            keys.append(str(path.relative_to(UPLOAD_DIR)))
            
    return keys
