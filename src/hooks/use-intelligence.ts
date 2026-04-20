"use client";

import { useState, useEffect, useCallback } from 'react';
import { ApiClient, type Insight, type BrainStats, type IngestionLog, type GraphData } from '@/lib/api';

export function useInsights() {
  const [insights, setInsights] = useState<Insight[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const fetchInsights = useCallback(async () => {
    try {
      setLoading(true);
      const data = await ApiClient.getInsights();
      setInsights(data);
      setError(null);
    } catch (err: any) {
      setError(err.message);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    fetchInsights();
  }, [fetchInsights]);

  return { insights, loading, error, refresh: fetchInsights };
}

export function useGraphStats() {
  const [stats, setStats] = useState<BrainStats>({ nodes: 0, edges: 0, tunnels: 0 });
  const [loading, setLoading] = useState(true);

  const fetchStats = useCallback(async () => {
    try {
      const data = await ApiClient.getGraphStats();
      setStats(data);
    } catch (err) {
      console.error('Failed to fetch graph stats', err);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    fetchStats();
  }, [fetchStats]);

  return { stats, loading, refresh: fetchStats };
}

export function useIngestion() {
  const [history, setHistory] = useState<IngestionLog[]>([]);
  const [uploading, setUploading] = useState(false);

  const fetchHistory = useCallback(async () => {
    try {
      const data = await ApiClient.getIngestionHistory();
      setHistory(data);
    } catch (err) {
      console.error('Failed to fetch history', err);
    }
  }, []);

  const upload = async (file: File) => {
    setUploading(true);
    try {
      const resp = await ApiClient.uploadFile(file);
      await fetchHistory();
      return resp.file_id;
    } catch (err) {
      console.error('Upload failed', err);
      throw err;
    } finally {
      setUploading(false);
    }
  };

  useEffect(() => {
    fetchHistory();
    // Poll for status changes every 3 seconds if any file is not done/failed
    const interval = setInterval(() => {
      fetchHistory();
    }, 3000);
    return () => clearInterval(interval);
  }, [fetchHistory]);

  return { history, upload, uploading, refresh: fetchHistory };
}

export function useGraphData(domain?: string) {
  const [data, setData] = useState<GraphData>({ nodes: [], edges: [] });
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const fetchGraph = async () => {
      try {
        setLoading(true);
        const graph = await ApiClient.getGraph(domain);
        setData(graph);
      } catch (err) {
        console.error('Failed to fetch graph data', err);
      } finally {
        setLoading(false);
      }
    };
    fetchGraph();
  }, [domain]);

  return { data, loading };
}
