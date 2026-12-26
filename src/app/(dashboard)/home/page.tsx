'use client';

import { useEffect, useState } from 'react';
import { motion } from 'framer-motion';
import { InsightCard } from '@/components/ui/InsightCard';
import { BrainStatsBar } from '@/components/ui/BrainStatsBar';
import { MaterialIcon } from '@/components/ui/MaterialIcon';
import { GlassCard } from '@/components/ui/GlassCard';
import { DomainBadge } from '@/components/ui/DomainBadge';
import { SACRED_DOMAINS, type DomainKey } from '@/lib/constants';
import { ApiClient } from '@/lib/api';
import Link from 'next/link';
import { useInsights, useGraphStats } from '@/hooks/use-intelligence';

// Loading Skeleton Components
function InsightSkeleton() {
  return (
    <div className="h-48 rounded-2xl bg-on-surface/5 animate-pulse" />
  );
}

export default function HomePage() {
  const { insights, loading: insightsLoading } = useInsights();
  const { stats, loading: statsLoading } = useGraphStats();
  const [digest, setDigest] = useState<{ headline: string; summary: string; new_nodes: number; new_tunnels: number; kappa: number } | null>(null);

  useEffect(() => {
    ApiClient.getWeeklyDigest().then(setDigest).catch(() => {});
  }, []);

  return (
    <div className="max-w-7xl mx-auto">
      {/* Header */}
      <motion.div
        className="mb-12"
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.6 }}
      >
        <h1 className="text-4xl md:text-5xl font-headline font-extrabold text-on-surface tracking-tighter mb-2">
          Life Mirror
        </h1>
        <p className="font-body text-on-surface-variant text-base">
          Your cognitive state at a glance.
        </p>
      </motion.div>

      <div className="grid grid-cols-1 lg:grid-cols-12 gap-8">
        {/* ===== LEFT: Main Content ===== */}
        <div className="lg:col-span-8 space-y-8">
          {/* Weekly Digest Hero */}
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6, delay: 0.1 }}
          >
            <GlassCard className="p-8 md:p-10 relative overflow-hidden">
              {/* Glow */}
              <div className="absolute top-0 right-0 w-48 h-48 bg-primary/10 rounded-full blur-[80px] -mr-20 -mt-20" />
              <div className="relative z-10">
                <div className="flex items-center gap-2 mb-6">
                  <MaterialIcon icon="auto_awesome" filled className="text-primary text-xl" />
                  <span className="font-label text-xs tracking-[0.1em] uppercase text-primary font-semibold">
                    Weekly Digest
                  </span>
                  <span className="text-on-surface-variant/40 font-mono text-xs ml-2">
                    Apr 14 - Apr 20
                  </span>
                </div>

                <h2 className="font-headline text-2xl md:text-3xl font-bold text-on-surface tracking-tight mb-4 max-w-2xl">
                  {digest ? digest.headline : 'Compiling your live cognitive state...'}
                </h2>

                <p className="font-body text-sm text-on-surface-variant/80 mb-8 max-w-xl leading-relaxed">
                  {digest ? digest.summary : 'Upload documents or notes to grow your graph, discover cross-domain tunnels, and populate your Life Mirror.'}
                </p>

                <div className="flex flex-wrap gap-3">
                  <Link
                    href="/brain"
                    className="px-5 py-2.5 rounded-xl bg-primary/10 text-primary border border-primary/20 font-body text-sm font-medium hover:bg-primary/20 transition-all flex items-center gap-2"
                  >
                    <MaterialIcon icon="psychology" size={18} />
                    Open Brain
                  </Link>
                  <Link
                    href="/ask"
                    className="px-5 py-2.5 rounded-xl bg-surface-bright/50 border border-outline-variant/10 text-on-surface/70 font-body text-sm hover:bg-on-surface/10 transition-all flex items-center gap-2"
                  >
                    <MaterialIcon icon="chat_bubble" size={18} />
                    Ask About This
                  </Link>
                </div>
              </div>
            </GlassCard>
          </motion.div>

          {/* Recent Insights */}
          <div>
            <div className="flex items-center justify-between mb-6">
              <h3 className="font-headline text-xl font-semibold text-on-surface">
                Recent Insights
              </h3>
              <button className="text-primary font-body text-xs font-medium hover:text-on-surface transition-colors">
                View All →
              </button>
            </div>

            <div className="space-y-4">
              {insightsLoading ? (
                <>
                  <InsightSkeleton />
                  <InsightSkeleton />
                  <InsightSkeleton />
                </>
              ) : insights.length > 0 ? (
                insights.map((insight) => (
                  <motion.div
                    key={insight.id}
                    initial={{ opacity: 0, y: 15 }}
                    animate={{ opacity: 1, y: 0 }}
                    transition={{ duration: 0.5 }}
                  >
                    <InsightCard 
                      {...insight} 
                      linkedNodes={insight.linked_nodes}
                    />
                  </motion.div>
                ))
              ) : (
                <div className="p-12 text-center glass-panel rounded-2xl border-dashed border-outline-variant/10">
                  <MaterialIcon icon="visibility_off" className="text-on-surface/20 text-3xl mb-4" />
                  <p className="text-on-surface/40 font-body text-sm">No insights available yet. Ingest data to start the metabolism.</p>
                </div>
              )}
            </div>
          </div>
        </div>

        {/* ===== RIGHT: Sidebar ===== */}
        <div className="lg:col-span-4 space-y-6">
          {/* Cognitive State */}
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6, delay: 0.15 }}
          >
            <GlassCard className="p-6 relative overflow-hidden">
              <div className="absolute top-0 right-0 w-32 h-32 bg-secondary/5 rounded-full blur-[50px] -mr-10 -mt-10" />
              <h4 className="font-label text-xs text-on-surface-variant tracking-[0.1em] uppercase mb-6 font-bold">
                Cognitive State
              </h4>

              {/* Mini orb */}
              <div className="relative w-32 h-32 mx-auto mb-6">
                <div className="absolute inset-0 rounded-full border border-primary/20 animate-pulse" />
                <div className="absolute inset-2 rounded-full glass-panel overflow-hidden">
                  <div className="absolute inset-[20%] rounded-full bg-linear-to-br from-primary/30 to-secondary/20 animate-[pulse_3s_infinite]" />
                  <div className="absolute inset-[35%] rounded-full bg-primary/30 blur-[8px]" />
                </div>
              </div>

              <BrainStatsBar label="Cognitive Load" value="Optimal" percent={75} className="mb-4" />
              <BrainStatsBar label="Synthesis Rate" value="Active" percent={62} />

              <Link
                href="/brain"
                className="mt-6 w-full flex items-center justify-center gap-2 py-3 rounded-xl border border-outline-variant/10 text-on-surface/60 font-body text-sm hover:bg-on-surface/5 hover:text-on-surface transition-all"
              >
                <MaterialIcon icon="psychology" size={18} />
                Open Full Brain
              </Link>
            </GlassCard>
          </motion.div>

          {/* Active Domains */}
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6, delay: 0.25 }}
          >
            <GlassCard className="p-6">
              <h4 className="font-label text-xs text-on-surface-variant tracking-[0.1em] uppercase mb-5 font-bold">
                Active Domains
              </h4>
              <div className="space-y-3">
                {(Object.keys(SACRED_DOMAINS) as DomainKey[]).map((key) => {
                  const domain = SACRED_DOMAINS[key];
                  return (
                    <Link
                      key={key}
                      href={`/domains/${key}`}
                      className="flex items-center justify-between p-3 rounded-xl hover:bg-on-surface/5 transition-all group"
                    >
                      <div className="flex items-center gap-3">
                        <div
                          className="w-2 h-2 rounded-full"
                          style={{ backgroundColor: domain.color, boxShadow: `0 0 8px ${domain.color}80` }}
                        />
                        <span className="font-body text-sm text-on-surface/70 group-hover:text-on-surface transition-colors">
                          {domain.label}
                        </span>
                      </div>
                      <MaterialIcon
                        icon="arrow_forward_ios"
                        size={12}
                        className="text-on-surface/20 group-hover:text-on-surface/50 transition-colors"
                      />
                    </Link>
                  );
                })}
              </div>
            </GlassCard>
          </motion.div>

          {/* Node count */}
          <div className="text-center py-4">
            <p className="font-label text-[10px] text-on-surface/20 tracking-[0.2em] uppercase">
              {statsLoading ? 'Calculating...' : `${stats.nodes.toLocaleString()} nodes • ${stats.edges.toLocaleString()} connections`}
            </p>
          </div>
        </div>
      </div>
    </div>
  );
}
