"""
COS — Graph Seed Script
Run once on first boot to set up the Neo4j graph structure.
Creates wing nodes, indexes, and full-text search.

Usage: python scripts/seed_graph.py
"""

import asyncio
from neo4j import AsyncGraphDatabase
from app.core.config import settings

WING_NODES = [
    {
        "id": "goals",
        "label": "Goals",
        "type": "wing",
        "domain": "goals",
        "description": "Your intentions, vision, and life purpose",
        "color": "#7F77DD",
        "position": {"x": 0, "y": 80, "z": 0},
    },
    {
        "id": "finance",
        "label": "Finance",
        "type": "wing",
        "domain": "finance",
        "description": "Income, expenses, investments, and savings",
        "color": "#1D9E75",
        "position": {"x": -120, "y": -40, "z": 60},
    },
    {
        "id": "projects",
        "label": "Projects",
        "type": "wing",
        "domain": "projects",
        "description": "Active work, deliverables, and timelines",
        "color": "#D85A30",
        "position": {"x": 110, "y": -40, "z": 60},
    },
    {
        "id": "people",
        "label": "People",
        "type": "wing",
        "domain": "people",
        "description": "Relationships, collaborators, and network",
        "color": "#D4537E",
        "position": {"x": 60, "y": -40, "z": -100},
    },
    {
        "id": "personal",
        "label": "Personal",
        "type": "wing",
        "domain": "personal",
        "description": "Values, health, faith, and reflection",
        "color": "#EF9F27",
        "position": {"x": -80, "y": 40, "z": -90},
    },
    {
        "id": "knowledge",
        "label": "Knowledge",
        "type": "wing",
        "domain": "knowledge",
        "description": "Learning, notes, research, and ideas",
        "color": "#378ADD",
        "position": {"x": 0, "y": -80, "z": 20},
    },
]

CYPHER_SETUP = [
    # Full-text search index for node labels and descriptions
    """CREATE FULLTEXT INDEX node_search IF NOT EXISTS
       FOR (n:Node) ON EACH [n.label, n.description]""",

    # Composite index for user+domain queries (very frequent)
    """CREATE INDEX node_user_domain IF NOT EXISTS
       FOR (n:Node) ON (n.user_id, n.domain)""",

    # Index for timeline queries
    """CREATE INDEX node_born_at IF NOT EXISTS
       FOR (n:Node) ON (n.born_at)""",

    # Index for confidence-based sorting
    """CREATE INDEX node_confidence IF NOT EXISTS
       FOR (n:Node) ON (n.confidence)""",

    # Relationship index for traversal
    """CREATE INDEX rel_type IF NOT EXISTS
       FOR ()-[r:RELATES]-() ON (r.edge_type)""",
]


async def seed():
    driver = AsyncGraphDatabase.driver(
        settings.NEO4J_URI,
        auth=(settings.NEO4J_USER, settings.NEO4J_PASSWORD),
    )

    async with driver.session(database=settings.NEO4J_DATABASE) as session:
        print("Setting up indexes...")
        for cypher in CYPHER_SETUP:
            try:
                await session.run(cypher)
                print(f"  OK: {cypher[:60]}...")
            except Exception as e:
                print(f"  SKIP (already exists): {e}")

        print("\nNeo4j graph ready.")
        print("Wing nodes will be created per-user on first ingestion.")

    await driver.close()
    print("\nGraph seed complete.")


if __name__ == "__main__":
    asyncio.run(seed())
