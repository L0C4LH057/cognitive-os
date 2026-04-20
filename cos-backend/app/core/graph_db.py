"""
COS — NetworkX Knowledge Graph Engine (Local)
In-memory graph with JSON persistence. No Neo4j required.
"""

import json
import math
import asyncio
from typing import Optional, List, Dict, Any
from datetime import datetime
from pathlib import Path
import networkx as nx

from app.core.config import settings

# Global in-memory graph
_graph: nx.MultiDiGraph = None
_lock = asyncio.Lock()


def _get_graph_path() -> Path:
    return Path(settings.GRAPH_FILE)


async def init_graph_db():
    global _graph
    _graph = nx.MultiDiGraph()
    path = _get_graph_path()
    
    if path.exists():
        try:
            with open(path, "r") as f:
                data = json.load(f)
                _graph = nx.node_link_graph(data, directed=True, multigraph=True)
            print(f"Loaded graph with {len(_graph.nodes)} nodes and {len(_graph.edges)} edges.")
        except Exception as e:
            print(f"Failed to load graph, starting fresh: {e}")
    else:
        path.parent.mkdir(parents=True, exist_ok=True)
        print("Initialized empty in-memory graph.")


async def _save_graph():
    """Debounced save to disk."""
    async with _lock:
        path = _get_graph_path()
        data = nx.node_link_data(_graph)
        with open(path, "w") as f:
            json.dump(data, f)


async def get_graph() -> nx.MultiDiGraph:
    return _graph


# ─────────────────────────────────────────────
# NODE OPERATIONS
# ─────────────────────────────────────────────

async def upsert_node(user_id: str, node: Dict[str, Any]) -> Dict:
    node_id = node["id"]
    now = datetime.utcnow().isoformat()
    
    if _graph.has_node(node_id):
        attrs = _graph.nodes[node_id]
        if attrs.get("user_id") != user_id:
            return attrs  # Security block
            
        attrs["description"] = node.get("description", attrs.get("description", ""))
        attrs["confidence"] = max(attrs.get("confidence", 0), node.get("confidence", 0.7))
        attrs["updated_at"] = now
        attrs["fact_count"] = attrs.get("fact_count", 0) + node.get("fact_count", 1)
        
        # Merge source_ids
        existing_sources = set(attrs.get("source_ids", []))
        new_sources = set(node.get("source_ids", []))
        attrs["source_ids"] = list(existing_sources.union(new_sources))
        
        _graph.nodes[node_id] = attrs
        await _save_graph()
        return attrs
    else:
        attrs = {
            "id": node_id,
            "user_id": user_id,
            "label": node["label"],
            "type": node.get("type", "room"),
            "domain": node["domain"],
            "description": node.get("description", ""),
            "confidence": node.get("confidence", 0.7),
            "born_at": node.get("born_at", now),
            "updated_at": now,
            "source_ids": node.get("source_ids", []),
            "fact_count": node.get("fact_count", 1),
        }
        _graph.add_node(node_id, **attrs)
        await _save_graph()
        return attrs


async def get_nodes(user_id: str, domain: Optional[str] = None,
                    node_type: Optional[str] = None,
                    born_before: Optional[str] = None) -> List[Dict]:
    nodes = []
    for nid, attrs in _graph.nodes(data=True):
        if attrs.get("user_id") != user_id:
            continue
        if domain and attrs.get("domain") != domain:
            continue
        if node_type and attrs.get("type") != node_type:
            continue
        if born_before and attrs.get("born_at", "") > born_before:
            continue
        nodes.append(attrs)
    
    return sorted(nodes, key=lambda x: x.get("confidence", 0), reverse=True)


# ─────────────────────────────────────────────
# EDGE OPERATIONS
# ─────────────────────────────────────────────

async def upsert_edge(user_id: str, source_id: str, target_id: str,
                      relation: str, weight: float = 0.5,
                      edge_type: str = "semantic",
                      metadata: Optional[Dict] = None) -> bool:
    if not _graph.has_node(source_id) or not _graph.has_node(target_id):
        return False
        
    now = datetime.utcnow().isoformat()
    
    # Check if edge exists with same relation
    existing_key = None
    if _graph.has_edge(source_id, target_id):
        for key, attrs in _graph[source_id][target_id].items():
            if attrs.get("relation") == relation:
                existing_key = key
                break
                
    if existing_key is not None:
        attrs = _graph[source_id][target_id][existing_key]
        attrs["weight"] = (attrs.get("weight", 0) + weight) / 2.0
        attrs["updated_at"] = now
        attrs["co_occur"] = attrs.get("co_occur", 0) + 1
    else:
        _graph.add_edge(source_id, target_id, 
                       relation=relation,
                       weight=weight,
                       edge_type=edge_type,
                       created_at=now,
                       updated_at=now,
                       co_occur=1,
                       metadata=metadata or {})
                       
    await _save_graph()
    return True


async def get_edges(user_id: str, node_id: Optional[str] = None,
                    edge_type: Optional[str] = None,
                    born_before: Optional[str] = None) -> List[Dict]:
    edges = []
    
    # Get all edges or edges for specific node
    edge_iter = _graph.edges(node_id, data=True) if node_id else _graph.edges(data=True)
    
    for src, tgt, attrs in edge_iter:
        # Check ownership of nodes
        if _graph.nodes[src].get("user_id") != user_id or _graph.nodes[tgt].get("user_id") != user_id:
            continue
            
        if edge_type and attrs.get("edge_type") != edge_type:
            continue
            
        if born_before and attrs.get("created_at", "") > born_before:
            continue
            
        edges.append({
            "source": src,
            "target": tgt,
            "relation": attrs.get("relation"),
            "weight": attrs.get("weight", 0.5),
            "edge_type": attrs.get("edge_type", "semantic")
        })
        
    return edges


# ─────────────────────────────────────────────
# GRAPH ANALYTICS
# ─────────────────────────────────────────────

async def compute_spreading_activation(
    user_id: str,
    query_node_ids: List[str],
    max_depth: int = None,
    decay: float = None,
) -> Dict[str, float]:
    max_depth = max_depth or settings.SPREADING_ACTIVATION_MAX_DEPTH
    decay = decay or settings.SPREADING_ACTIVATION_DECAY

    valid_seeds = [nid for nid in query_node_ids if _graph.has_node(nid) and _graph.nodes[nid].get("user_id") == user_id]
    activation: Dict[str, float] = {nid: 1.0 for nid in valid_seeds}
    
    if not valid_seeds:
        return {}

    frontier = list(valid_seeds)
    current_decay = 1.0

    for _ in range(max_depth):
        current_decay *= decay
        next_frontier = []

        for node_id in frontier:
            # Undirected traversal for spreading activation
            neighbors = list(_graph.successors(node_id)) + list(_graph.predecessors(node_id))
            for nid in set(neighbors):
                if _graph.nodes[nid].get("user_id") != user_id:
                    continue
                    
                # get weight (avg of all edges between node_id and nid)
                weight = 0.5
                if _graph.has_edge(node_id, nid):
                    edges = _graph[node_id][nid]
                    weight = sum(e.get("weight", 0.5) for e in edges.values()) / max(1, len(edges))
                elif _graph.has_edge(nid, node_id):
                    edges = _graph[nid][node_id]
                    weight = sum(e.get("weight", 0.5) for e in edges.values()) / max(1, len(edges))

                score = activation.get(node_id, 0) * weight * current_decay
                if nid in activation:
                    activation[nid] += score
                else:
                    activation[nid] = score
                    next_frontier.append(nid)

        frontier = next_frontier
        if not frontier:
            break

    return dict(sorted(activation.items(), key=lambda x: -x[1]))


async def discover_tunnels(user_id: str) -> List[Dict]:
    """Find cross-domain connections with high mutual information."""
    tunnels = []
    
    # Get all nodes for user
    user_nodes = [n for n, attr in _graph.nodes(data=True) if attr.get("user_id") == user_id]
    
    # Naive O(N^2) mutual info - in a real system we'd optimize this
    for i in range(len(user_nodes)):
        for j in range(i + 1, len(user_nodes)):
            n1, n2 = user_nodes[i], user_nodes[j]
            attr1, attr2 = _graph.nodes[n1], _graph.nodes[n2]
            
            if attr1.get("domain") == attr2.get("domain"):
                continue
                
            sources1 = set(attr1.get("source_ids", []))
            sources2 = set(attr2.get("source_ids", []))
            
            shared = len(sources1.intersection(sources2))
            if shared == 0:
                continue
                
            total1 = max(len(sources1), 1)
            total2 = max(len(sources2), 1)
            
            p_ab = shared / max(total1, total2)
            p_a = total1 / max(total1, total2)
            p_b = total2 / max(total1, total2)
            
            if p_ab > 0:
                mi = p_ab * math.log2(p_ab / (p_a * p_b))
                normalized_mi = max(0, min(1, (mi + 1) / 2))
                
                if normalized_mi >= settings.TUNNEL_DISCOVERY_THRESHOLD:
                    tunnels.append({
                        "source_id": n1,
                        "source_domain": attr1.get("domain"),
                        "source_label": attr1.get("label"),
                        "target_id": n2,
                        "target_domain": attr2.get("domain"),
                        "target_label": attr2.get("label"),
                        "mutual_information": round(normalized_mi, 3),
                        "shared_sources": shared,
                    })

    return sorted(tunnels, key=lambda x: -x["mutual_information"])


async def compute_coherence(user_id: str) -> Dict[str, float]:
    user_nodes = [attr for n, attr in _graph.nodes(data=True) if attr.get("user_id") == user_id]
    total = len(user_nodes)
    
    if total == 0:
        return {"kappa": 0.0, "dissipation": 0.0, "total_nodes": 0}
        
    domain_counts = {}
    for attr in user_nodes:
        dom = attr.get("domain", "mixed")
        domain_counts[dom] = domain_counts.get(dom, 0) + 1
        
    h_sem = 0.0
    for count in domain_counts.values():
        p = count / total
        if p > 0:
            h_sem -= p * math.log2(p)
            
    num_domains = len(domain_counts)
    kappa = 1 - (h_sem / math.log2(max(num_domains, 2)))
    
    # Calculate dissipation (proxy via low confidence edges)
    # Get all edges where source and target are user_id
    user_edges = []
    low_conf_count = 0
    
    for u, v, attrs in _graph.edges(data=True):
        if _graph.nodes[u].get("user_id") == user_id and _graph.nodes[v].get("user_id") == user_id:
            user_edges.append(attrs)
            if attrs.get("weight", 0.5) < 0.3:
                low_conf_count += 1
                
    total_edges = max(len(user_edges), 1)
    dissipation = (low_conf_count / total_edges) / settings.SEMANTIC_TEMPERATURE

    return {
        "kappa": round(max(0.0, min(1.0, kappa)), 4),
        "dissipation": round(dissipation, 4),
        "total_nodes": total,
        "domain_distribution": domain_counts,
        "semantic_entropy": round(h_sem, 4),
    }


async def get_graph_stats(user_id: str) -> Dict[str, Any]:
    nodes = 0
    tunnels = 0
    for n, attr in _graph.nodes(data=True):
        if attr.get("user_id") == user_id:
            nodes += 1
            if attr.get("type") == "tunnel":
                tunnels += 1
                
    edges = 0
    for u, v in _graph.edges():
        if _graph.nodes[u].get("user_id") == user_id and _graph.nodes[v].get("user_id") == user_id:
            edges += 1
            
    return {
        "nodes": nodes,
        "edges": edges,
        "tunnels": tunnels,
    }
