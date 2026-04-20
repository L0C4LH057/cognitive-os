'use client';

import type { CSSProperties } from 'react';

interface MaterialIconProps {
  icon: string;
  filled?: boolean;
  className?: string;
  size?: number;
  style?: CSSProperties;
}

export function MaterialIcon({ icon, filled = false, className = '', size, style }: MaterialIconProps) {
  return (
    <span
      className={`material-symbols-outlined ${filled ? 'filled' : ''} ${className}`}
      style={{ ...(size ? { fontSize: size } : {}), ...style }}
    >
      {icon}
    </span>
  );
}
