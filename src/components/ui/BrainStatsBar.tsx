interface BrainStatsBarProps {
  label: string;
  value: string;
  percent: number;
  className?: string;
}

export function BrainStatsBar({ label, value, percent, className = '' }: BrainStatsBarProps) {
  return (
    <div className={`flex flex-col gap-2 ${className}`}>
      <div className="flex justify-between items-center text-xs font-label text-on-surface-variant tracking-wider uppercase">
        <span>{label}</span>
        <span className="text-secondary font-semibold">{value}</span>
      </div>
      <div className="h-1.5 w-full bg-surface-container-high rounded-full overflow-hidden">
        <div
          className="h-full bg-linear-to-r from-primary to-secondary rounded-full transition-all duration-700"
          style={{ width: `${percent}%` }}
        />
      </div>
    </div>
  );
}
