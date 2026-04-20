'use client';

import Link from 'next/link';
import { motion } from 'framer-motion';
import { MaterialIcon } from '@/components/ui/MaterialIcon';

export default function PhilosophySection() {
  return (
    <section id="philosophy" className="py-32 px-6">
      <motion.div
        className="max-w-4xl mx-auto text-center"
        initial={{ opacity: 0, y: 20 }}
        whileInView={{ opacity: 1, y: 0 }}
        viewport={{ once: true }}
        transition={{ duration: 0.8 }}
      >
        <p className="font-label text-xs tracking-[0.3em] text-primary uppercase mb-6">
          The Philosophy
        </p>
        <h2 className="text-4xl md:text-6xl font-headline font-extrabold text-on-surface tracking-tighter mb-8 leading-[1.1]">
          We are the architects of our cognition.
        </h2>
        <p className="font-body text-lg text-on-surface-variant max-w-2xl mx-auto leading-relaxed mb-12">
          In the age of information overload, a second mind is not a luxury
          — it is an evolutionary imperative. COS exists to externalize your
          intelligence, allowing you to reason beyond the limits of biology.
        </p>
        <Link
          href="/welcome"
          className="inline-flex items-center gap-3 px-10 py-4 rounded-xl bg-primary text-on-primary font-body text-base font-semibold hover:bg-primary-dim transition-all shadow-[0_0_40px_rgba(171,163,255,0.25)]"
        >
          Begin Your Neural Expansion
          <MaterialIcon icon="arrow_forward" />
        </Link>
      </motion.div>
    </section>
  );
}
