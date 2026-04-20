'use client';

import { useRef } from 'react';
import { motion, useScroll, useTransform } from 'framer-motion';
import Link from 'next/link';
import dynamic from 'next/dynamic';
import styles from './Hero.module.css';

// Neural canvas — must be client-only (uses canvas + useTheme)
const NeuralCanvas = dynamic(() => import('./NeuralCanvas'), { ssr: false });

// ── Cubic bezier easing as typed tuple ──
const ease: [number, number, number, number] = [0.22, 1, 0.36, 1];

export default function Hero() {
  const containerRef = useRef<HTMLElement>(null);

  // Scroll-driven parallax: tracks this 200vh section
  const { scrollYProgress } = useScroll({
    target: containerRef,
    offset: ['start start', 'end end'],
  });

  // Parallax transforms — cinematic entry into the neural net
  // Text scales down, drifts up, and fades out fast
  const textY = useTransform(scrollYProgress, [0, 0.3], [0, -100]);
  const textScale = useTransform(scrollYProgress, [0, 0.3], [1, 0.9]);
  const textOpacity = useTransform(scrollYProgress, [0, 0.25], [1, 0]);
  
  // Canvas scales UP massively (entering the brain)
  const canvasScale = useTransform(scrollYProgress, [0, 0.8], [1, 5]);
  // The canvas starts losing opacity in the second half
  const canvasOpacity = useTransform(scrollYProgress, [0.5, 0.9], [1, 0]);

  // Rings and scroll indicator fade out super fast
  const ringsOpacity = useTransform(scrollYProgress, [0, 0.15], [1, 0]);
  const indicatorOpacity = useTransform(scrollYProgress, [0, 0.1], [1, 0]);

  return (
    <section ref={containerRef} className={styles.heroWrap}>
      <div className={styles.stickyHero}>
        {/* ── Animated background layers ── */}
        <div className={styles.meshGradient} aria-hidden="true" />
        <div className={styles.ambientOrb1} aria-hidden="true" />
        <div className={styles.ambientOrb2} aria-hidden="true" />
        <div className={styles.ambientOrb3} aria-hidden="true" />

        {/* ── Neural particle canvas — parallax on scroll ── */}
        <motion.div
          className={styles.canvasWrap}
          style={{ scale: canvasScale, opacity: canvasOpacity }}
          aria-hidden="true"
        >
          <NeuralCanvas />
        </motion.div>

        {/* ── Decorative rings ── */}
        <motion.div className={styles.orbitalRing} style={{ opacity: ringsOpacity }} aria-hidden="true">
          <span className={styles.orbitalDot} />
          <span className={styles.orbitalDot} />
          <span className={styles.orbitalDot} />
          <span className={styles.orbitalDot} />
        </motion.div>
        <motion.div className={styles.orbitalRingInner} style={{ opacity: ringsOpacity }} aria-hidden="true" />

        {/* ── Radial vignette ── */}
        <div className={styles.vignette} aria-hidden="true" />

        {/* ── Content — parallax text ── */}
        <motion.div
          className={styles.content}
          style={{ y: textY, scale: textScale, opacity: textOpacity }}
        >
          {/* Eyebrow chip */}
          <motion.div
            className={styles.eyebrowChip}
            initial={{ opacity: 0, scale: 0.9 }}
            animate={{ opacity: 1, scale: 1 }}
            transition={{ duration: 0.6, delay: 0.2, ease }}
          >
            <span className={styles.eyebrowDot} />
            Cognitive Operating System
          </motion.div>

          {/* Headline */}
          <motion.h1
            className={styles.heading}
            initial={{ opacity: 0, y: 32 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.8, delay: 0.35, ease }}
          >
            <span className={styles.headingLine}>Mental processing,</span>
            <span className={styles.gradientText}>externalized.</span>
          </motion.h1>

          {/* Subtext */}
          <motion.p
            className={styles.subtext}
            initial={{ opacity: 0, y: 24 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.7, delay: 0.55, ease }}
          >
            An artificial neural architecture that learns alongside you.
            Organize, synthesize, and reason beyond the limits of biology
            — with absolute privacy.
          </motion.p>

          {/* CTAs */}
          <motion.div
            className={styles.ctaRow}
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.7, delay: 0.75, ease }}
          >
            <Link href="/welcome" className={styles.ctaPrimary}>
              Get Started
              <span className="material-symbols-outlined !text-[18px]">arrow_forward</span>
            </Link>
            <a href="#domains" className={styles.ctaSecondary}>
              Explore Domains
              <span className="material-symbols-outlined !text-[18px]">expand_more</span>
            </a>
          </motion.div>
        </motion.div>

        {/* ── Scroll indicator ── */}
        <motion.div
          className={styles.scrollIndicator}
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          transition={{ delay: 1.4, duration: 0.8 }}
          style={{ opacity: indicatorOpacity }}
        >
          <div className={styles.scrollMouse}>
            <div className={styles.scrollWheel} />
          </div>
          <span className={styles.scrollLabel}>Scroll to explore</span>
        </motion.div>
      </div>
    </section>
  );
}
