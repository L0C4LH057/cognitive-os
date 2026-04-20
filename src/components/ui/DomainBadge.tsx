import { SACRED_DOMAINS, type DomainKey } from '@/lib/constants';

interface DomainBadgeProps {
  domain: DomainKey;
  className?: string;
}

export function DomainBadge({ domain, className = '' }: DomainBadgeProps) {
  const config = SACRED_DOMAINS[domain];
  return (
    <span
      className={`inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-[11px] font-label font-medium tracking-wide ${className}`}
      style={{
        backgroundColor: `${config.color}15`,
        borderColor: `${config.color}33`,
        color: config.color,
        borderWidth: '0.5px',
        borderStyle: 'solid',
      }}
    >
      <span
        className="w-1.5 h-1.5 rounded-full"
        style={{ backgroundColor: config.color }}
      />
      {config.label}
    </span>
  );
}
