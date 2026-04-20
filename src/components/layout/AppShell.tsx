import { ReactNode } from 'react';
import { SideNavBar } from './SideNavBar';
import { TopNavBar } from './TopNavBar';
import { BottomNavBar } from './BottomNavBar';

interface AppShellProps {
  children: ReactNode;
  pageTitle?: string;
}

export function AppShell({ children, pageTitle }: AppShellProps) {
  return (
    <div className="relative z-10 flex min-h-screen">
      {/* Atmospheric blobs */}
      <div className="liquid-blob-1" />
      <div className="liquid-blob-2" />

      {/* Navigation */}
      <SideNavBar />
      <TopNavBar pageTitle={pageTitle} />

      {/* Main content */}
      <main className="flex-1 ml-0 md:ml-72 pt-24 px-6 md:px-12 pb-24 min-h-screen relative z-10">
        {children}
      </main>

      {/* Mobile bottom nav */}
      <BottomNavBar />
    </div>
  );
}
