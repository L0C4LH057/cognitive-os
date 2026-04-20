'use client';

import Link from 'next/link';
import { motion } from 'framer-motion';
import { MaterialIcon } from '@/components/ui/MaterialIcon';

export default function IdentityPage() {
  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.8 }}
      className="flex flex-col items-center"
    >
      {/* Step indicator */}
      <div className="flex gap-2.5 mb-16">
        <div className="w-2 h-2 rounded-full bg-primary/40" />
        <div className="w-2 h-2 rounded-full bg-primary shadow-[0_0_10px_rgba(171,163,255,0.5)]" />
        <div className="w-2 h-2 rounded-full bg-on-surface/20" />
      </div>

      <p className="font-label text-xs tracking-[0.3em] text-primary uppercase mb-4 font-semibold">
        Identity Construction
      </p>

      <h1 className="text-3xl md:text-4xl font-headline font-extrabold text-on-surface tracking-tighter mb-3 text-center">
        Seed your neural core.
      </h1>

      <p className="font-body text-on-surface-variant text-sm text-center max-w-md mb-10 leading-relaxed">
        Every Oracle requires a foundation. Tell us who you are so we can begin
        calibrating the synthesis engine.
      </p>

      {/* Identity Form */}
      <div className="w-full glass-panel rounded-2xl p-8 space-y-6">
        <div>
          <label className="block font-label text-xs text-on-surface-variant tracking-[0.05em] uppercase mb-2">
            Oracle Name
          </label>
          <input
            type="text"
            placeholder="How should the system address you?"
            className="w-full bg-surface-dim border border-outline-variant/10 rounded-xl px-4 py-3 text-sm text-on-surface font-body focus:outline-none focus:border-primary/50 focus:ring-1 focus:ring-primary/30 transition-all placeholder:text-on-surface/20"
          />
        </div>

        <div>
          <label className="block font-label text-xs text-on-surface-variant tracking-[0.05em] uppercase mb-2">
            Neural Identifier
          </label>
          <input
            type="email"
            placeholder="your@email.com"
            className="w-full bg-surface-dim border border-outline-variant/10 rounded-xl px-4 py-3 text-sm text-on-surface font-body focus:outline-none focus:border-primary/50 focus:ring-1 focus:ring-primary/30 transition-all placeholder:text-on-surface/20"
          />
        </div>

        <div>
          <label className="block font-label text-xs text-on-surface-variant tracking-[0.05em] uppercase mb-2">
            Primary Intent
          </label>
          <select className="w-full bg-surface-dim border border-outline-variant/10 rounded-xl px-4 py-3 text-sm text-on-surface font-body focus:outline-none focus:border-primary/50 focus:ring-1 focus:ring-primary/30 transition-all appearance-none">
            <option value="">Select your primary use case...</option>
            <option value="productivity">Productivity & Focus</option>
            <option value="knowledge">Knowledge Management</option>
            <option value="finances">Financial Intelligence</option>
            <option value="projects">Project Orchestration</option>
            <option value="life-os">Full Life OS</option>
          </select>
        </div>
      </div>

      {/* Action */}
      <div className="flex gap-4 mt-10 w-full">
        <Link
          href="/welcome"
          className="flex-1 flex items-center justify-center gap-2 py-3 rounded-xl border border-outline-variant/10 text-on-surface/60 font-body text-sm hover:bg-on-surface/5 transition-all"
        >
          <MaterialIcon icon="arrow_back" size={16} />
          Back
        </Link>
        <Link
          href="/ingestion"
          className="flex-1 flex items-center justify-center gap-2 py-3 rounded-xl bg-primary text-on-primary font-body font-semibold text-sm hover:bg-primary-dim transition-all shadow-[0_0_20px_rgba(171,163,255,0.2)]"
        >
          Continue
          <MaterialIcon icon="arrow_forward" size={16} />
        </Link>
      </div>
    </motion.div>
  );
}
