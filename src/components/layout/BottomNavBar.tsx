'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { MaterialIcon } from '@/components/ui/MaterialIcon';
import { BOTTOM_NAV_ITEMS } from '@/lib/constants';

export function BottomNavBar() {
  const pathname = usePathname();

  return (
    <nav className="fixed bottom-0 left-0 w-full z-50 flex justify-around items-center px-4 h-20 pb-[env(safe-area-inset-bottom)] bg-surface/90 backdrop-blur-lg rounded-t-3xl border-t border-outline-variant/5 shadow-[0_-10px_40px_rgba(0,0,0,0.6)] md:hidden">
      {BOTTOM_NAV_ITEMS.map((item) => {
        const isActive = pathname === item.href || pathname.startsWith(item.href + '/');
        return (
          <Link
            key={item.href}
            href={item.href}
            className={`flex flex-col items-center justify-center w-16 h-16 rounded-full relative transition-all duration-500 ${
              isActive
                ? 'text-primary scale-110 shadow-[0_0_15px_rgba(171,163,255,0.3)]'
                : 'text-on-surface-variant opacity-60 hover:opacity-100 hover:text-secondary'
            }`}
          >
            {isActive && (
              <div className="absolute inset-0 bg-primary/10 rounded-full" />
            )}
            <MaterialIcon icon={item.icon} filled={isActive} className="text-2xl mb-1" />
            <span className="font-label text-[10px] uppercase tracking-widest font-semibold">
              {item.label}
            </span>
          </Link>
        );
      })}
    </nav>
  );
}
