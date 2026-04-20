'use client';

import Link from 'next/link';
import { motion } from 'framer-motion';
import { MaterialIcon } from '@/components/ui/MaterialIcon';

export default function WelcomePage() {
  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.8 }}
      className="flex flex-col items-center text-center"
    >
      {/* Step indicator */}
      <div className="flex gap-2.5 mb-16">
        <div className="w-2 h-2 rounded-full bg-primary shadow-[0_0_10px_rgba(171,163,255,0.5)]" />
        <div className="w-2 h-2 rounded-full bg-on-surface/20" />
        <div className="w-2 h-2 rounded-full bg-on-surface/20" />
      </div>

      {/* Orb */}
      <motion.div
        className="relative w-48 h-48 mb-12"
        animate={{ scale: [1, 1.02, 1] }}
        transition={{ duration: 4, repeat: Infinity, ease: 'easeInOut' }}
      >
        <div className="absolute inset-0 rounded-full border border-primary/20 animate-pulse" />
        <div className="absolute inset-4 rounded-full glass-panel-heavy border-outline-variant/20 overflow-hidden">
          <div className="absolute inset-[20%] rounded-full bg-linear-to-br from-primary/30 via-secondary/20 to-tertiary/15 animate-[pulse_4s_infinite]" />
          <div className="absolute inset-[30%] rounded-full bg-linear-to-tr from-primary/40 to-secondary/30 blur-[15px]" />
          <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-6 h-6 rounded-full bg-on-surface/30 blur-[4px]" />
        </div>
      </motion.div>

      {/* Content */}
      <p className="font-label text-xs tracking-[0.3em] text-primary uppercase mb-4 font-semibold">
        Welcome
      </p>

      <h1 className="text-4xl md:text-5xl font-headline font-extrabold text-on-surface tracking-tighter leading-[1.1] mb-6">
        Meet your<br />second mind.
      </h1>

      <p className="font-body text-on-surface-variant text-base max-w-md mb-12 leading-relaxed">
        COS is a cognitive companion that organizes your thoughts, tracks your
        evolution, and surfaces connections you&apos;d otherwise miss.
      </p>

      {/* CTA */}
      <Link
        href="/identity"
        className="flex items-center gap-3 px-10 py-4 rounded-xl bg-primary text-on-primary font-body font-semibold hover:bg-primary-dim transition-all shadow-[0_0_30px_rgba(171,163,255,0.3)]"
      >
        Begin building your brain
        <MaterialIcon icon="arrow_forward" size={18} />
      </Link>
    </motion.div>
  );
}
