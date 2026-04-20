'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { MaterialIcon } from '@/components/ui/MaterialIcon';
import { PRIMARY_NAV_ITEMS, SACRED_DOMAINS } from '@/lib/constants';
import { ThemeToggle } from '@/components/ThemeToggle';
import type { DomainKey } from '@/lib/constants';

export function SideNavBar() {
  const pathname = usePathname();

  return (
    <nav className="hidden md:flex fixed left-0 top-0 bottom-0 w-72 flex-col p-4 z-40">
      <div className="h-[calc(100vh-2rem)] m-0 rounded-3xl border-[0.5px] border-outline-variant/30 shadow-2xl bg-surface/80 backdrop-blur-2xl flex flex-col justify-between py-8 px-6">
        {/* Brand Header */}
        <div className="flex items-center gap-4 mb-10 pl-2">
          <div className="w-10 h-10 rounded-full glass-panel flex items-center justify-center bg-primary/10 border-[0.5px] border-primary/30">
            <MaterialIcon icon="psychology" filled className="text-primary" />
          </div>
          <div>
            <h1 className="text-primary font-headline font-bold text-lg leading-tight tracking-tight">
              Cognitive OS
            </h1>
            <p className="font-body text-xs text-on-surface-variant/70 tracking-wide uppercase">
              The Obsidian Oracle
            </p>
          </div>
        </div>

        {/* Primary Nav */}
        <div className="flex-1 space-y-1">
          {PRIMARY_NAV_ITEMS.map((item) => {
            const isActive = pathname === item.href || pathname.startsWith(item.href + '/');
            return (
              <Link
                key={item.href}
                href={item.href}
                className={`flex items-center gap-3 px-4 py-3 rounded-xl font-body text-sm font-medium tracking-wide transition-all duration-200 ${
                  isActive
                    ? 'bg-primary/10 text-primary'
                    : 'text-on-surface-variant/60 hover:text-on-surface hover:bg-on-surface/5'
                }`}
              >
                <MaterialIcon icon={item.icon} filled={isActive} />
                {item.label}
              </Link>
            );
          })}
        </div>

        {/* Sacred Domains Section */}
        <div className="mt-8 pt-8 border-t border-outline-variant/30 space-y-1">
          <p className="px-4 mb-4 font-body text-[10px] text-on-surface-variant/50 uppercase tracking-[0.1em] font-bold">
            Sacred Domains
          </p>
          {(Object.keys(SACRED_DOMAINS) as DomainKey[]).map((key) => {
            const domain = SACRED_DOMAINS[key];
            const isActive = pathname === `/domains/${key}`;
            return (
              <Link
                key={key}
                href={`/domains/${key}`}
                className={`flex items-center gap-3 px-4 py-2.5 rounded-xl font-body text-xs font-medium transition-all duration-200 group ${
                  isActive
                    ? 'text-on-surface border-[0.5px]'
                    : 'text-on-surface-variant/60 hover:bg-on-surface/5'
                }`}
                style={
                  isActive
                    ? { backgroundColor: `${domain.color}15`, borderColor: `${domain.color}33`, color: domain.color }
                    : undefined
                }
              >
                <MaterialIcon
                  icon={domain.icon}
                  filled={isActive}
                  className={`text-[18px] transition-colors duration-200 ${
                    isActive ? '' : `group-hover:text-[${domain.color}]`
                  }`}
                  size={18}
                />
                {domain.label}
              </Link>
            );
          })}
        </div>

        {/* Global Controls / Theme */}
        <div className="mt-auto pt-6 flex items-center justify-between border-t border-outline-variant/30 px-2">
          <div className="flex items-center gap-2">
             <div className="w-8 h-8 rounded-full bg-linear-to-br from-primary/30 to-secondary/30 flex justify-center items-center">
                <span className="text-xs font-bold text-on-surface">U</span>
             </div>
             <span className="text-xs font-medium text-on-surface-variant">Profile</span>
          </div>
          <div className="flex items-center gap-2">
            <span className="text-xs text-on-surface-variant">Theme</span>
            <ThemeToggle />
          </div>
        </div>
      </div>
    </nav>
  );
}
