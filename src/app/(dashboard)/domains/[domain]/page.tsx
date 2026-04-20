'use client';

import { use } from 'react';
import { motion } from 'framer-motion';
import { notFound } from 'next/navigation';
import { SACRED_DOMAINS, type DomainKey } from '@/lib/constants';
import { MaterialIcon } from '@/components/ui/MaterialIcon';
import { GlassCard } from '@/components/ui/GlassCard';
import { DomainBadge } from '@/components/ui/DomainBadge';
import { useGraphData } from '@/hooks/use-intelligence';

// Domain-specific mock data
const DOMAIN_DATA: Record<string, {
  insight: string;
  metrics: { label: string; value: string; trend?: string; barPercent?: number; barThreshold?: string }[];
  rooms: { code: string; icon: string; title: string; description: string; nodes: number }[];
  connections: { label: string; domain: DomainKey }[];
}> = {
  goals: {
    insight: 'Q4 milestone velocity has increased by 18%. Recommend consolidating 3 parallel objectives into a unified strategic vector.',
    metrics: [
      { label: 'Active Goals', value: '12', trend: '+3 this month' },
      { label: 'Completion Rate', value: '67%', barPercent: 67, barThreshold: 'Target: 80%' },
    ],
    rooms: [
      { code: 'RM-01', icon: 'flag', title: 'Strategic Objectives', description: 'Long-term vision and multi-year targets.', nodes: 8 },
      { code: 'RM-02', icon: 'speed', title: 'Velocity Tracking', description: 'Sprint-level progress and milestone mapping.', nodes: 15 },
      { code: 'RM-03', icon: 'calendar_today', title: 'Timeline Matrix', description: 'Temporal dependencies and deadline cascades.', nodes: 6 },
    ],
    connections: [
      { label: 'Project Alpha Funding', domain: 'finance' },
      { label: 'Q4 Design Sprint', domain: 'projects' },
    ],
  },
  finance: {
    insight: 'Runway extended by 4.2 months. Suggest shifting excess operational capital into low-risk yield bearing nodes within the next 48 hours.',
    metrics: [
      { label: 'Total Liquidity', value: '$2.4M', trend: '+12.4% vs last quarter' },
      { label: 'Monthly Burn', value: '$42.8K', barPercent: 35, barThreshold: 'Threshold ($120K)' },
    ],
    rooms: [
      { code: 'RM-01', icon: 'login', title: 'Income Streams', description: 'Active revenue channels, recurring subscriptions, and passive yield.', nodes: 4 },
      { code: 'RM-02', icon: 'sync_alt', title: 'Operations', description: 'Daily burn, infrastructure costs, and recurring liabilities.', nodes: 12 },
      { code: 'RM-03', icon: 'account_balance', title: 'Treasury', description: 'Cold storage, long-term investments, and strategic reserves.', nodes: 3 },
    ],
    connections: [
      { label: 'Project Alpha Funding', domain: 'projects' },
      { label: 'Q4 Acquisition Target', domain: 'goals' },
      { label: 'Payroll Distribution', domain: 'people' },
    ],
  },
  projects: {
    insight: 'Project Alpha is 78% complete but the design review phase has extended 4 days beyond estimate. Consider reallocating review bandwidth.',
    metrics: [
      { label: 'Active Projects', value: '7', trend: '2 nearing completion' },
      { label: 'Blocked Tasks', value: '3', trend: 'Design review bottleneck' },
    ],
    rooms: [
      { code: 'RM-01', icon: 'rocket_launch', title: 'Active Builds', description: 'Projects currently in implementation phase.', nodes: 7 },
      { code: 'RM-02', icon: 'archive', title: 'Archives', description: 'Completed projects and their post-mortem analyses.', nodes: 23 },
      { code: 'RM-03', icon: 'lightbulb', title: 'Concepts', description: 'Pre-development ideas and feasibility assessments.', nodes: 11 },
    ],
    connections: [
      { label: 'Budget Allocation', domain: 'finance' },
      { label: 'Team Resources', domain: 'people' },
    ],
  },
  people: {
    insight: 'Communication frequency with your design team has dropped 40% this week. This correlates with the blocked design review tasks.',
    metrics: [
      { label: 'Network Size', value: '156', trend: '+8 this month' },
      { label: 'Active Contacts', value: '34', trend: 'Last 7 days' },
    ],
    rooms: [
      { code: 'RM-01', icon: 'work', title: 'Professional', description: 'Colleagues, clients, and business relationships.', nodes: 89 },
      { code: 'RM-02', icon: 'favorite', title: 'Personal', description: 'Family, friends, and close connections.', nodes: 42 },
      { code: 'RM-03', icon: 'public', title: 'Community', description: 'Online communities and thought leaders.', nodes: 25 },
    ],
    connections: [
      { label: 'Team Assignments', domain: 'projects' },
      { label: 'Mentorship Goals', domain: 'goals' },
    ],
  },
  personal: {
    insight: 'Your circadian rhythm analysis suggests shifting deep-work blocks to 08:00 for a 14% efficiency gain based on recent performance metrics.',
    metrics: [
      { label: 'Sleep Score', value: '82/100', trend: '+5 vs last week' },
      { label: 'Focus Hours', value: '6.2h/day', barPercent: 78, barThreshold: 'Target: 8h' },
    ],
    rooms: [
      { code: 'RM-01', icon: 'self_improvement', title: 'Wellness', description: 'Health metrics, exercise, and biometric data.', nodes: 18 },
      { code: 'RM-02', icon: 'psychology', title: 'Mindfulness', description: 'Meditation sessions, journal entries, and reflections.', nodes: 31 },
      { code: 'RM-03', icon: 'schedule', title: 'Routines', description: 'Daily habits, rituals, and productivity patterns.', nodes: 14 },
    ],
    connections: [
      { label: 'Productivity Correlation', domain: 'projects' },
      { label: 'Health Goals', domain: 'goals' },
    ],
  },
  knowledge: {
    insight: 'Recent reading on "Quantum Biology" correlates strongly with your systems design notes. Semantic density increased 24% this week.',
    metrics: [
      { label: 'Total Articles', value: '342', trend: '+28 this month' },
      { label: 'Unprocessed', value: '17', trend: 'In queue' },
    ],
    rooms: [
      { code: 'RM-01', icon: 'auto_stories', title: 'Reading List', description: 'Articles, books, and research papers.', nodes: 156 },
      { code: 'RM-02', icon: 'edit_note', title: 'Notes', description: 'Personal annotations, summaries, and highlights.', nodes: 98 },
      { code: 'RM-03', icon: 'all_inclusive', title: 'Connections', description: 'Cross-reference map between knowledge nodes.', nodes: 88 },
    ],
    connections: [
      { label: 'Research Projects', domain: 'projects' },
      { label: 'Learning Goals', domain: 'goals' },
    ],
  },
};

export default function DomainPage({ params }: { params: Promise<{ domain: string }> }) {
  const { domain } = use(params);

  if (!SACRED_DOMAINS[domain as DomainKey]) {
    notFound();
  }

  const key = domain as DomainKey;
  const config = SACRED_DOMAINS[key];
  const data = DOMAIN_DATA[key];
  
  const { data: graphData, loading } = useGraphData(key);
  const realRooms = graphData.nodes.filter(n => n.type === 'room');
  const displayRooms = realRooms.length > 0 
    ? realRooms.map((r, idx) => ({
        code: `RM-${(idx + 1).toString().padStart(2, '0')}`,
        icon: 'folder',
        title: r.label,
        description: r.description || `Entities connected to ${r.label}`,
        nodes: graphData.edges.filter(e => e.source === r.id || e.target === r.id).length
      }))
    : data.rooms;

  return (
    <div className="max-w-[1600px] mx-auto">
      {/* Ambient domain glow */}
      <div
        className="fixed inset-0 pointer-events-none z-0"
        style={{
          background: `radial-gradient(circle at top left, ${config.color}15, #080810)`,
        }}
      />

      {/* Header */}
      <motion.header
        className="mb-12 relative z-10"
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.6 }}
      >
        <div
          className="inline-flex items-center gap-2 px-3 py-1 rounded-full text-xs font-body font-semibold tracking-wider uppercase mb-4"
          style={{ backgroundColor: `${config.color}15`, borderColor: `${config.color}33`, color: config.color, border: '0.5px solid' }}
        >
          <span className="w-2 h-2 rounded-full animate-pulse" style={{ backgroundColor: config.color }} />
          Domain Active
        </div>

        <h1 className="text-6xl md:text-8xl font-headline font-extrabold text-on-surface tracking-tighter leading-none mb-4">
          {config.label}<span style={{ color: config.color }}>.</span>
        </h1>
        <p className="text-on-surface-variant font-body text-lg md:text-xl max-w-2xl font-light">
          {config.subtitle}
        </p>
      </motion.header>

      {/* Bento Grid */}
      <div className="grid grid-cols-1 md:grid-cols-12 gap-6 md:gap-8 auto-rows-min relative z-10">
        {/* Oracle Insight (hero) */}
        <motion.div
          className="md:col-span-12 lg:col-span-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ delay: 0.1 }}
        >
          <GlassCard className="p-8 md:p-10 relative overflow-hidden ambient-shadow">
            <div
              className="absolute top-0 right-0 w-64 h-64 rounded-full blur-3xl -mr-20 -mt-20"
              style={{ backgroundColor: `${config.color}15` }}
            />
            <div className="relative z-10">
              <div className="flex items-center gap-2 mb-8">
                <MaterialIcon icon="auto_awesome" filled className="text-xl" style={{ color: config.color }} />
                <h3 className="font-body text-sm font-medium tracking-widest uppercase" style={{ color: config.color }}>
                  Oracle Insight
                </h3>
              </div>
              <p className="font-headline text-3xl md:text-4xl text-on-surface font-semibold leading-tight mb-6 max-w-3xl">
                {data.insight}
              </p>
            </div>
            <div className="relative z-10 flex flex-wrap gap-4 mt-4">
              <button
                className="px-5 py-2.5 rounded-xl text-on-surface font-body text-sm font-medium transition-colors border-[0.5px] border-outline-variant/10 flex items-center gap-2 group hover:text-on-surface bg-surface-bright/80"
                style={{ ['--tw-hover-bg' as string]: config.color }}
              >
                <span>View Analysis</span>
                <MaterialIcon icon="arrow_forward" size={18} className="group-hover:translate-x-1 transition-transform" />
              </button>
            </div>
          </GlassCard>
        </motion.div>

        {/* Metrics */}
        <div className="md:col-span-12 lg:col-span-4 flex flex-col gap-6">
          {data.metrics.map((metric, i) => (
            <motion.div
              key={i}
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ delay: 0.15 + i * 0.1 }}
              className="bg-surface-container-low border-[0.5px] border-outline-variant/10 rounded-2xl p-6 relative overflow-hidden group transition-colors"
            >
              {i === 0 && (
                <div className="absolute top-4 right-4 w-2 h-2 rounded-full" style={{ backgroundColor: config.color, boxShadow: `0 0 10px ${config.color}80` }} />
              )}
              <p className="font-body text-xs text-on-surface-variant tracking-wider uppercase mb-2">
                {metric.label}
              </p>
              <h4 className="font-headline text-4xl text-on-surface font-bold tracking-tight mb-1">
                {metric.value}
              </h4>
              {metric.trend && (
                <div className="flex items-center text-sm gap-1" style={{ color: config.color }}>
                  <MaterialIcon icon="trending_up" size={16} />
                  <span className="font-medium">{metric.trend}</span>
                </div>
              )}
              {metric.barPercent !== undefined && (
                <>
                  <div className="mt-4 h-1.5 w-full bg-surface-container-high rounded-full overflow-hidden">
                    <div className="h-full rounded-full" style={{ width: `${metric.barPercent}%`, backgroundColor: config.color }} />
                  </div>
                  <div className="flex justify-between mt-2 font-body text-[10px] text-on-surface-variant">
                    <span>Current</span>
                    <span>{metric.barThreshold}</span>
                  </div>
                </>
              )}
            </motion.div>
          ))}
        </div>

        {/* Rooms Header */}
        <div className="md:col-span-12 mt-8 mb-2 flex items-center justify-between">
          <h3 className="font-headline text-xl text-on-surface font-medium">{config.label} Rooms</h3>
          <button className="text-sm font-medium flex items-center gap-1 hover:text-on-surface transition-colors" style={{ color: config.color }}>
            Manage Architecture
            <MaterialIcon icon="account_tree" size={16} />
          </button>
        </div>

        {/* Room Cards */}
        {loading ? (
          <div className="md:col-span-12 py-8 text-center text-on-surface-variant font-body">Loading real nodes...</div>
        ) : displayRooms.map((room, i) => (
          <motion.div
            key={room.code + i}
            className="md:col-span-6 lg:col-span-4"
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ delay: 0.3 + i * 0.1 }}
          >
            <div className="bg-surface-container-low border-[0.5px] border-outline-variant/10 rounded-2xl p-6 hover:bg-surface-bright/50 transition-all cursor-pointer group flex flex-col h-full min-h-[240px]">
              <div className="flex justify-between items-start mb-6">
                <div
                  className="w-12 h-12 rounded-xl bg-surface-dim border border-outline-variant/5 flex items-center justify-center text-on-surface group-hover:border-outline-variant/20 transition-colors"
                  style={{ ['--group-hover-color' as string]: `${config.color}33` }}
                >
                  <MaterialIcon icon={room.icon} filled />
                </div>
                <span className="bg-surface-dim px-2 py-1 rounded-lg text-[10px] font-mono text-on-surface-variant border border-outline-variant/5">
                  {room.code}
                </span>
              </div>
              <div className="mt-auto">
                <h4 className="font-headline text-xl text-on-surface font-semibold mb-2 line-clamp-1" title={room.title}>{room.title}</h4>
                <p className="font-body text-sm text-on-surface-variant line-clamp-2 mb-4">{room.description}</p>
                <div className="flex items-center gap-3 border-t border-outline-variant/5 pt-4">
                  <div className="w-6 h-6 rounded-full bg-surface border border-surface-container flex items-center justify-center text-[10px]" style={{ color: config.color }}>
                    {room.nodes}
                  </div>
                  <span className="text-xs text-on-surface-variant font-body">Active Connections</span>
                </div>
              </div>
            </div>
          </motion.div>
        ))}

        {/* Cross-Domain Connections */}
        <div className="md:col-span-12 mt-12">
          <h3 className="font-headline text-sm text-on-surface-variant uppercase tracking-widest mb-6">
            Cross-Domain Connections
          </h3>
          <div className="flex flex-wrap gap-4">
            {data.connections.map((conn, i) => {
              const connDomain = SACRED_DOMAINS[conn.domain];
              return (
                <div
                  key={i}
                  className="glass-panel px-4 py-2.5 rounded-full flex items-center gap-3 group cursor-pointer hover:bg-on-surface/10 transition-colors"
                >
                  <div
                    className="w-2 h-2 rounded-full"
                    style={{ backgroundColor: connDomain.color, boxShadow: `0 0 6px ${connDomain.color}99` }}
                  />
                  <span className="font-body text-sm text-on-surface">{conn.label}</span>
                  <MaterialIcon icon="arrow_outward" className="text-on-surface-variant group-hover:text-on-surface transition-colors" size={16} />
                </div>
              );
            })}
          </div>
        </div>
      </div>
    </div>
  );
}
