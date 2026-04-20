'use client';

import { usePathname } from 'next/navigation';
import { MaterialIcon } from '@/components/ui/MaterialIcon';
import { ThemeToggle } from '@/components/ThemeToggle';

interface TopNavBarProps {
  pageTitle?: string;
}

export function TopNavBar({ pageTitle }: TopNavBarProps) {
  const pathname = usePathname();

  // Derive page title from pathname if not provided
  const displayTitle = pageTitle || (() => {
    if (pathname.startsWith('/home')) return 'Life Mirror';
    if (pathname.startsWith('/brain')) return 'Nexus';
    if (pathname.startsWith('/upload')) return 'Ingestion Hub';
    if (pathname.startsWith('/ask')) return 'Ask';
    if (pathname.startsWith('/settings')) return 'Configuration';
    if (pathname.startsWith('/domains/')) {
      const slug = pathname.split('/').pop() ?? '';
      return slug.charAt(0).toUpperCase() + slug.slice(1);
    }
    return '';
  })();

  return (
    <header className="fixed top-0 left-0 right-0 z-50 flex justify-between items-center px-6 py-3 md:left-72">
      <div className="w-full flex justify-between items-center glass-nav rounded-full mt-4 mx-4 shadow-[0_20px_40px_rgba(0,0,0,0.4)] px-6 py-3">
        {/* Left: Brand + Page */}
        <div className="flex items-center gap-2">
          <img src="/logo-transparent.png" alt="COS Logo" className="h-[20px] md:h-[22px] w-auto object-contain drop-shadow-md logo-adaptive" />
          {displayTitle && (
            <>
              <div className="h-4 w-[1px] bg-outline-variant/50 mx-3" />
              <span className="font-body text-sm font-medium text-on-surface-variant">
                {displayTitle}
              </span>
            </>
          )}
        </div>

        {/* Center: Search */}
        <div className="hidden md:flex items-center bg-surface-variant/30 border border-outline-variant/30 rounded-full px-4 py-1.5 w-64 glass-panel hover:bg-surface-variant/50 transition-all duration-300">
          <MaterialIcon icon="search" className="text-on-surface-variant/60 text-[18px] mr-2" size={18} />
          <input
            className="bg-transparent border-none text-sm text-on-surface placeholder-on-surface-variant/60 focus:ring-0 focus:outline-none w-full p-0 h-6"
            placeholder="Query Oracle..."
            type="text"
          />
        </div>

        {/* Right: Actions */}
        <div className="flex items-center gap-3">
          <ThemeToggle />
          <button className="w-10 h-10 rounded-full flex items-center justify-center text-primary hover:bg-surface-variant/50 transition-all duration-300 glass-panel">
            <MaterialIcon icon="notifications" />
          </button>
          <button className="w-10 h-10 rounded-full flex items-center justify-center text-primary hover:bg-surface-variant/50 transition-all duration-300 glass-panel overflow-hidden border border-outline-variant/40">
            <div className="w-full h-full bg-linear-to-br from-primary/30 to-secondary/30 flex items-center justify-center">
              <span className="text-sm font-bold text-on-primary-container">U</span>
            </div>
          </button>
        </div>
      </div>
    </header>
  );
}
