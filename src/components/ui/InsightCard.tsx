import { SACRED_DOMAINS, type DomainKey } from '@/lib/constants';
import { DomainBadge } from './DomainBadge';
import { MaterialIcon } from './MaterialIcon';

interface InsightCardProps {
  type: 'connection' | 'evolution' | 'pattern';
  title: string;
  description: string;
  domains: DomainKey[];
  timestamp: string;
  linkedNodes?: { label: string }[];
}

const TYPE_CONFIG = {
  connection: { icon: 'all_inclusive', label: 'Connection Detected' },
  evolution: { icon: 'trending_up', label: 'Concept Evolution' },
  pattern: { icon: 'radar', label: 'Pattern Warning' },
} as const;

export function InsightCard({
  type,
  title,
  description,
  domains,
  timestamp,
  linkedNodes,
}: InsightCardProps) {
  const typeConfig = TYPE_CONFIG[type];

  // Build gradient from domain colors
  const gradientColors = domains.map((d) => SACRED_DOMAINS[d].color);
  const accentStyle =
    gradientColors.length > 1
      ? { background: `linear-gradient(to bottom, ${gradientColors.join(', ')})` }
      : { backgroundColor: gradientColors[0] };

  return (
    <article className="glass-panel rounded-2xl p-6 transition-all duration-300 hover:bg-on-surface/5 relative overflow-hidden">
      {/* Left accent bar */}
      <div
        className="absolute left-0 top-0 bottom-0 w-1 opacity-70"
        style={accentStyle}
      />

      {/* Header */}
      <div className="flex items-start justify-between mb-6">
        <div className="flex gap-2 flex-wrap">
          {domains.map((d) => (
            <DomainBadge key={d} domain={d} />
          ))}
        </div>
        <span className="font-label text-[11px] text-on-surface/30">{timestamp}</span>
      </div>

      {/* Body */}
      <div className="mb-6">
        <div className="flex items-center gap-2 mb-2 text-on-surface/50 font-label text-xs uppercase tracking-widest font-semibold">
          <MaterialIcon icon={typeConfig.icon} size={16} />
          {typeConfig.label}
        </div>
        <h4 className="font-headline text-2xl font-semibold text-on-surface tracking-tight mb-2">
          {title}
        </h4>
        <p className="font-body text-sm text-on-surface-variant/80 leading-relaxed">
          {description}
        </p>
      </div>

      {/* Linked nodes */}
      {linkedNodes && linkedNodes.length > 0 && (
        <div className="flex items-center gap-3 pt-4 border-t border-outline-variant/5">
          <span className="font-label text-xs text-on-surface/40 mr-2">Linked Nodes:</span>
          {linkedNodes.map((node, i) => (
            <button
              key={i}
              className="px-3 py-1.5 rounded-lg bg-surface-bright/50 border border-outline-variant/10 font-label text-xs text-on-surface/70 hover:border-secondary/50 hover:text-secondary transition-all"
            >
              {node.label}
            </button>
          ))}
        </div>
      )}
    </article>
  );
}
