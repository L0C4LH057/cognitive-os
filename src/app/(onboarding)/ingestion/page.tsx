'use client';

import Link from 'next/link';
import { motion } from 'framer-motion';
import { MaterialIcon } from '@/components/ui/MaterialIcon';

export default function IngestionPage() {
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
        <div className="w-2 h-2 rounded-full bg-primary/40" />
        <div className="w-2 h-2 rounded-full bg-primary shadow-[0_0_10px_rgba(171,163,255,0.5)]" />
      </div>

      <p className="font-label text-xs tracking-[0.3em] text-primary uppercase mb-4 font-semibold">
        Initial Data Drop
      </p>

      <h1 className="text-3xl md:text-4xl font-headline font-extrabold text-on-surface tracking-tighter mb-3 text-center">
        Feed the Oracle.
      </h1>

      <p className="font-body text-on-surface-variant text-sm text-center max-w-md mb-10 leading-relaxed">
        Drop any files here to begin seeding your knowledge graph. The system accepts
        documents, images, and data exports.
      </p>

      {/* Drop Zone */}
      <div className="w-full glass-panel rounded-2xl p-12 border-dashed border-outline-variant/20 flex flex-col items-center justify-center text-center mb-8 hover:border-primary/40 hover:bg-on-surface/5 transition-all duration-300 cursor-pointer group">
        <div className="w-16 h-16 rounded-full bg-primary/10 border border-primary/20 flex items-center justify-center mb-6 group-hover:bg-primary/20 transition-all">
          <MaterialIcon icon="cloud_upload" className="text-primary text-3xl" />
        </div>

        <p className="font-body text-sm text-on-surface/60 mb-3">
          Drag files here or <span className="text-primary font-medium cursor-pointer">browse</span>
        </p>

        <p className="font-label text-[10px] text-on-surface/30 tracking-wider uppercase">
          PDF • TXT • CSV • JSON • Images
        </p>
      </div>

      {/* Processing indicators */}
      <div className="w-full glass-panel rounded-xl p-4 flex items-center gap-4 mb-4">
        <div className="w-2 h-2 rounded-full bg-secondary animate-pulse" />
        <span className="font-body text-xs text-on-surface-variant">
          Neural ingestion engine standing by...
        </span>
      </div>

      {/* Actions */}
      <div className="flex gap-4 mt-6 w-full">
        <Link
          href="/identity"
          className="flex-1 flex items-center justify-center gap-2 py-3 rounded-xl border border-outline-variant/10 text-on-surface/60 font-body text-sm hover:bg-on-surface/5 transition-all"
        >
          <MaterialIcon icon="arrow_back" size={16} />
          Back
        </Link>
        <Link
          href="/home"
          className="flex-1 flex items-center justify-center gap-2 py-3 rounded-xl bg-primary text-on-primary font-body font-semibold text-sm hover:bg-primary-dim transition-all shadow-[0_0_20px_rgba(171,163,255,0.2)]"
        >
          Launch Oracle
          <MaterialIcon icon="rocket_launch" size={16} />
        </Link>
      </div>
    </motion.div>
  );
}
