import { ReactNode } from 'react';

interface GlassCardProps {
  children: ReactNode;
  variant?: 'default' | 'heavy';
  className?: string;
  rounded?: string;
}

export function GlassCard({
  children,
  variant = 'default',
  className = '',
  rounded = 'rounded-2xl',
}: GlassCardProps) {
  const base = variant === 'heavy' ? 'glass-panel-heavy' : 'glass-panel';
  return (
    <div className={`${base} ${rounded} ${className}`}>
      {children}
    </div>
  );
}
