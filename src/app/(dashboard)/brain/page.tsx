"use client";

import dynamic from 'next/dynamic';
import { SACRED_DOMAINS, type DomainKey } from '@/lib/constants';
import { useGraphStats } from '@/hooks/use-intelligence';
import { GlassCard } from '@/components/ui/GlassCard';
import { MaterialIcon } from '@/components/ui/MaterialIcon';
import { motion } from 'framer-motion';

// Dynamic import to avoid SSR issues with Three.js
const BrainScene = dynamic(
  () => import('@/components/brain/BrainScene').then((mod) => ({ default: mod.BrainScene })),
  { ssr: false, loading: () => (
    <div className="w-full h-full flex items-center justify-center">
      <div className="w-8 h-8 rounded-full border-2 border-primary/30 border-t-primary animate-spin" />
    </div>
  )}
);

export default function BrainPage() {
  const { stats, loading } = useGraphStats();

  return (
    <div className="relative -mx-6 md:-mx-12 -mt-24 min-h-screen">
      {/* Full-screen canvas */}
      <div className="absolute inset-0 z-0">
        <BrainScene />
      </div>

      {/* Overlay UI */}
      <div className="relative z-10 p-6 md:p-12 pt-28 flex flex-col md:flex-row justify-between items-start gap-6 pointer-events-none min-h-screen">
        {/* Left: System Status */}
        <motion.div
          className="pointer-events-auto w-full md:w-80"
          initial={{ opacity: 0, x: -20 }}
          animate={{ opacity: 1, x: 0 }}
          transition={{ duration: 0.6, delay: 0.3 }}
        >
          <GlassCard variant="heavy" className="p-6">
            <div className="flex items-center gap-2 mb-6">
              <div className="w-2 h-2 rounded-full bg-secondary animate-pulse shadow-[0_0_8px_rgba(90,167,252,0.5)]" />
              <span className="font-label text-xs tracking-[0.1em] uppercase text-secondary font-medium">
                System Online
              </span>
            </div>

            <h3 className="font-headline text-lg font-semibold text-on-surface mb-6">
              Neural Map
            </h3>

            <div className="space-y-4">
              <div className="flex justify-between items-center">
                <span className="font-body text-xs text-on-surface-variant">Total Nodes</span>
                <span className="font-headline text-sm text-on-surface font-semibold">
                  {loading ? '...' : stats.nodes.toLocaleString()}
                </span>
              </div>
              <div className="flex justify-between items-center">
                <span className="font-body text-xs text-on-surface-variant">Connections</span>
                <span className="font-headline text-sm text-on-surface font-semibold">
                  {loading ? '...' : stats.edges.toLocaleString()}
                </span>
              </div>
              <div className="flex justify-between items-center">
                <span className="font-body text-xs text-on-surface-variant">Synthesis Rate</span>
                <span className="font-headline text-sm text-secondary font-semibold">Active</span>
              </div>

              <div className="h-px bg-on-surface/5 my-2" />

              {/* Domain legend */}
              <div className="space-y-2">
                {(Object.keys(SACRED_DOMAINS) as DomainKey[]).map((key) => {
                  const d = SACRED_DOMAINS[key];
                  return (
                    <div key={key} className="flex items-center gap-3">
                      <div
                        className="w-2 h-2 rounded-full"
                        style={{ backgroundColor: d.color, boxShadow: `0 0 6px ${d.color}80` }}
                      />
                      <span className="font-body text-xs text-on-surface/60">{d.label}</span>
                    </div>
                  );
                })}
              </div>
            </div>
          </GlassCard>
        </motion.div>

        {/* Right: Node Inspector */}
        <motion.div
          className="pointer-events-auto w-full md:w-72 md:self-end"
          initial={{ opacity: 0, x: 20 }}
          animate={{ opacity: 1, x: 0 }}
          transition={{ duration: 0.6, delay: 0.5 }}
        >
          <GlassCard variant="heavy" className="p-6">
            <div className="flex items-center gap-2 mb-4">
              <MaterialIcon icon="info" className="text-primary" size={18} />
                <span className="font-label text-xs tracking-[0.1em] uppercase text-on-surface-variant font-medium">
                  {loading ? 'Booting...' : `Powered by your ${stats.nodes.toLocaleString()} nodes`}
                </span>
            </div>

            <div className="text-center py-8">
              <MaterialIcon icon="touch_app" className="text-on-surface/20 text-4xl mb-3" />
              <p className="font-body text-xs text-on-surface/30">
                Click a node to inspect
              </p>
            </div>
          </GlassCard>
        </motion.div>
      </div>

      {/* Bottom Timeline Scrubber */}
      <motion.div
        className="absolute bottom-6 left-6 right-6 z-10 pointer-events-auto"
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.6, delay: 0.7 }}
      >
        <GlassCard variant="heavy" className="p-4 rounded-full">
          <div className="flex items-center gap-4">
            <MaterialIcon icon="history" className="text-on-surface-variant" size={18} />
            <div className="flex-1 h-1 bg-surface-container-high rounded-full overflow-hidden">
              <div className="h-full w-3/4 bg-linear-to-r from-primary to-secondary rounded-full" />
            </div>
            <span className="font-mono text-[10px] text-on-surface-variant">T-30d</span>
            <span className="font-mono text-[10px] text-primary font-bold">NOW</span>
          </div>
        </GlassCard>
      </motion.div>
    </div>
  );
}
