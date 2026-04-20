import type { DomainKey } from './constants';

export interface Insight {
  id: string;
  type: 'connection' | 'evolution' | 'pattern';
  title: string;
  description: string;
  domains: DomainKey[];
  timestamp: string;
  linkedNodes?: LinkedNode[];
}

export interface LinkedNode {
  id: string;
  label: string;
  type: 'document' | 'note' | 'person' | 'timeline';
}

export interface BrainNode {
  id: string;
  label: string;
  domain: DomainKey;
  position: [number, number, number];
  size: number;
  connections: string[];
}

export interface ChatMessage {
  id: string;
  role: 'user' | 'cos';
  content: string;
  domains?: DomainKey[];
  citations?: Citation[];
  timestamp: string;
}

export interface Citation {
  id: string;
  label: string;
  icon: string;
}

export interface IngestionLogItem {
  id: string;
  filename: string;
  timestamp: string;
  status: 'complete' | 'processing' | 'pending';
  description: string;
  domain?: DomainKey;
  subNodes?: string[];
}

export interface IngestionHistoryItem {
  id: string;
  source: string;
  type: string;
  domains: DomainKey[];
  status: 'integrated' | 'processing' | 'failed';
  date: string;
  icon: string;
}

export interface DomainMetric {
  label: string;
  value: string;
  trend?: {
    direction: 'up' | 'down' | 'flat';
    label: string;
  };
  barPercent?: number;
  barThreshold?: string;
}

export interface DomainRoom {
  id: string;
  code: string;
  icon: string;
  title: string;
  description: string;
  activeNodes: number;
}

export interface WeeklyDigest {
  dateRange: string;
  headline: string;
  highlightDomain: DomainKey;
  description: string;
  progressPercent: number;
}
