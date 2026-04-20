import { type DomainKey } from './constants';

export interface IngestionLog {
  id: string;
  filename: string;
  status: 'queued' | 'reading' | 'classifying' | 'extracting' | 'connecting' | 'done' | 'failed';
  domain?: DomainKey;
  fact_count: number;
  node_count: number;
  edge_count: number;
  tunnel_count: number;
  processed_at?: string;
  error_message?: string;
}

export interface Insight {
  id: string;
  type: 'connection' | 'evolution' | 'pattern';
  title: string;
  description: string;
  domains: DomainKey[];
  timestamp: string;
  linked_nodes?: { id: string; label: string }[];
  is_pinned: boolean;
}

export interface Node {
  id: string;
  label: string;
  type: 'wing' | 'room' | 'leaf' | 'tunnel';
  domain: string;
  description?: string;
  confidence: number;
  born_at: string;
}

export interface Edge {
  source: string;
  target: string;
  relation: string;
  weight: number;
  edge_type: string;
}

export interface GraphData {
  nodes: Node[];
  edges: Edge[];
}

export interface BrainStats {
  nodes: number;
  edges: number;
  tunnels: number;
}

export class ApiClient {
  private static async request<T>(endpoint: string, options?: RequestInit): Promise<T> {
    const isFormData = options?.body instanceof FormData;
    const defaultHeaders: HeadersInit = isFormData ? {} : { 'Content-Type': 'application/json' };

    const response = await fetch(`/api${endpoint}`, {
      ...options,
      headers: {
        ...defaultHeaders,
        ...options?.headers,
      },
    });

    if (!response.ok) {
      let errorMessage = `Request failed with status ${response.status}`;
      try {
        const errorJson = await response.json();
        errorMessage = errorJson.message || errorJson.detail || errorMessage;
      } catch (e) {
        // Fallback if parsing fails (e.g. 502 Bad Gateway HTML)
      }
      throw new Error(errorMessage);
    }

    return response.json();
  }

  // Ingestion
  static uploadFile(file: File): Promise<{ file_id: string; status: string }> {
    const formData = new FormData();
    formData.append('file', file);
    return this.request('/ingest/upload', {
      method: 'POST',
      body: formData,
      headers: {
        // Content-Type should not be set for FormData
      },
    });
  }

  static getIngestionStatus(fileId: string): Promise<IngestionLog> {
    return this.request(`/ingest/status/${fileId}`);
  }

  static getIngestionHistory(): Promise<IngestionLog[]> {
    return this.request('/ingest/history');
  }

  // Insights
  static getInsights(): Promise<Insight[]> {
    return this.request('/insights/feed');
  }

  static pinInsight(id: string): Promise<void> {
    return this.request(`/insights/${id}/pin`, { method: 'POST' });
  }

  static dismissInsight(id: string): Promise<void> {
    return this.request(`/insights/${id}/dismiss`, { method: 'POST' });
  }

  // Graph
  static getGraph(domain?: string): Promise<GraphData> {
    const query = domain ? `?domain=${domain}` : '';
    return this.request(`/graph/full${query}`);
  }

  static getGraphStats(): Promise<BrainStats> {
    return this.request('/graph/stats');
  }

  // Conversation
  static async sendChatMessage(
    message: string,
    onChunk: (chunk: string) => void,
    sessionId?: string
  ): Promise<void> {
    const response = await fetch('/api/conversation/message', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ message, session_id: sessionId }),
    });

    if (!response.ok) throw new Error('Failed to send message');
    if (!response.body) throw new Error('No response body');

    const reader = response.body.getReader();
    const decoder = new TextDecoder();

    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      const chunk = decoder.decode(value);
      // FastAPI SSE usually prefixed with data:
      const lines = chunk.split('\n');
      for (const line of lines) {
        if (line.startsWith('data: ')) {
          onChunk(line.slice(6));
        }
      }
    }
  }
}
