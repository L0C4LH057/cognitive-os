'use client';

import { motion } from 'framer-motion';
import { SACRED_DOMAINS } from '@/lib/constants';
import type { DomainKey } from '@/lib/constants';
import { DomainCard } from '@/components/ui/DomainCard';

export default function DomainCardSection() {
  return (
    <section id="domains" className="py-24 px-6 max-w-7xl mx-auto">
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        whileInView={{ opacity: 1, y: 0 }}
        viewport={{ once: true }}
        transition={{ duration: 0.6 }}
        className="mb-16 text-center md:text-left"
      >
        <p className="font-label text-xs tracking-[0.3em] text-on-surface-variant uppercase mb-3">
          Sacred Architecture
        </p>
        <h2 className="text-4xl md:text-6xl font-headline font-extrabold text-on-surface tracking-tighter mb-4">
          Six Cognitive Domains
        </h2>
        <p className="font-body text-on-surface-variant text-lg max-w-2xl">
          Every facet of your existence, organized into a living neural
          architecture.
        </p>
      </motion.div>

      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
        {(Object.keys(SACRED_DOMAINS) as DomainKey[]).map((key, i) => (
          <motion.div
            key={key}
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            viewport={{ once: true }}
            transition={{ duration: 0.5, delay: i * 0.1 }}
          >
            <DomainCard domain={key} />
          </motion.div>
        ))}
      </div>
    </section>
  );
}
