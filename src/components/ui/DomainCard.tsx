import { SACRED_DOMAINS, type DomainKey } from '@/lib/constants';

interface DomainCardProps {
  domain: DomainKey;
}

export function DomainCard({ domain }: DomainCardProps) {
  const config = SACRED_DOMAINS[domain];
  return (
    <div
      className={`glass-panel rounded-[1rem] p-8 flex flex-col gap-6 domain-bg-${domain} relative overflow-hidden group`}
    >
      {/* Glow blob */}
      <div
        className="absolute -right-10 -top-10 w-40 h-40 rounded-full blur-[50px] transition-all duration-500"
        style={{
          backgroundColor: `${config.color}33`,
        }}
      />

      <div className="flex items-center gap-3 relative z-10">
        <div
          className="w-2 h-2 rounded-full"
          style={{ backgroundColor: config.color }}
        />
        <span className="font-label text-[13px] tracking-wider text-on-surface uppercase">
          {config.label}
        </span>
      </div>

      <div className="relative z-10">
        <h3 className="text-2xl font-semibold font-headline text-on-surface mb-2">
          {config.description}
        </h3>
        <p className="text-sm text-on-surface-variant font-body">
          {config.subtitle}
        </p>
      </div>
    </div>
  );
}
