'use client';

import Link from 'next/link';
import { LANDING_NAV_ITEMS } from '@/lib/constants';
import Hero from '@/components/Hero';
import ScrollStory from '@/components/Hero/ScrollStory';
import DomainCardSection from '@/components/home/DomainCardSection';
import PhilosophySection from '@/components/home/PhilosophySection';
import { ThemeToggle } from '@/components/ThemeToggle';

export default function LandingPage() {
  return (
    <div className="min-h-screen overflow-x-hidden selection:bg-primary-container selection:text-on-primary-container bg-background">
      {/* ============================================
          NAVIGATION
          ============================================ */}
      <nav className="fixed top-0 left-0 right-0 z-50 flex justify-between items-center px-6 py-3 max-w-7xl mx-auto rounded-full mt-4 glass-nav shadow-[0_20px_40px_rgba(0,0,0,0.4)]">
        <div className="flex items-center gap-8">
          <img src="/logo-transparent.png" alt="COS Logo" className="h-[60px] md:h-[60px] w-auto object-contain drop-shadow-md logo-adaptive" />
          <div className="hidden md:flex items-center gap-1">
            {LANDING_NAV_ITEMS.map((item) => (
              <a
                key={item.href}
                href={item.href}
                className="px-4 py-2 rounded-full text-sm font-body text-on-surface-variant hover:text-on-surface hover:bg-surface-variant/30 transition-all duration-300"
              >
                {item.label}
              </a>
            ))}
          </div>
        </div>
        <div className="flex items-center gap-2 md:gap-4">
          <ThemeToggle />
          <Link
            href="/home"
            className="font-body text-sm font-medium text-on-surface-variant hover:text-on-surface transition-colors hidden md:block px-2"
          >
            Login
          </Link>
          <Link
            href="/welcome"
            className="font-body text-sm font-medium px-5 py-2 rounded-full bg-primary text-on-primary hover:bg-primary-dim transition-all shadow-[0_0_16px_rgba(90,81,181,0.3)]"
          >
            Get Access
          </Link>
        </div>
      </nav>

      {/* ============================================
          HERO SECTION
          ============================================ */}
      <Hero />

      {/* ============================================
          SCROLL STORY — COS Architecture
          ============================================ */}
      <ScrollStory />

      {/* ============================================
          DOMAINS BENTO GRID
          ============================================ */}
      <DomainCardSection />

      {/* ============================================
          PHILOSOPHY SECTION
          ============================================ */}
      <PhilosophySection />

      {/* ============================================
          FOOTER
          ============================================ */}
      <footer className="py-12 px-6 border-t border-outline-variant/30 bg-abyss">
        <div className="max-w-7xl mx-auto flex flex-col md:flex-row justify-between items-center gap-4 text-center md:text-left">
          <div className="flex items-center gap-3">
            <span className="text-xl font-bold text-primary tracking-tight font-headline">
              COS
            </span>
            <span className="text-xs text-on-surface-variant font-body">
              Cognitive Operating System © {new Date().getFullYear()}
            </span>
          </div>
          <div className="flex gap-6 text-xs text-on-surface-variant font-body">
            <a href="#" className="hover:text-on-surface transition-colors">Privacy</a>
            <a href="#" className="hover:text-on-surface transition-colors">Terms</a>
            <a href="#" className="hover:text-on-surface transition-colors">Security</a>
          </div>
        </div>
      </footer>
    </div>
  );
}
