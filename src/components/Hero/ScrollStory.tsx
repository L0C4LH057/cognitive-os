'use client';

import { useRef } from 'react';
import { motion, useScroll, useTransform } from 'framer-motion';
import Image from 'next/image';
import styles from './ScrollStory.module.css';

// ── Cubic bezier typed tuple ──
const ease: [number, number, number, number] = [0.22, 1, 0.36, 1];

// ── COS story sections ──
const STORY_SECTIONS = [
  {
    id: 'kernel',
    eyebrow: 'The Kernel',
    heading: 'Your cognition,\ngoverned.',
    body: 'Traditional AI is stateless — it forgets everything between sessions. COS is a persistent cognitive kernel that maintains canonical state, validates every reasoning step before execution, and makes your entire thinking history replayable and auditable.',
    image: '/images/landing/cos-kernel.png',
    imageAlt: 'Neural kernel visualization showing interconnected brain pathways',
    accent: 'var(--sys-primary)',
    features: [
      { icon: 'memory', label: 'Persistent State' },
      { icon: 'verified', label: 'Validation Gate' },
      { icon: 'history', label: 'Full Auditability' },
    ],
  },
  {
    id: 'knowledge',
    eyebrow: 'Knowledge Metabolism',
    heading: 'Meaning as a\nliving field.',
    body: 'Your uploaded documents don\'t sit in folders — they\'re metabolized into a knowledge graph governed by semantic physics. The system monitors coherence, detects conceptual drift, and surfaces hidden connections between ideas you\'d never find alone.',
    image: '/images/landing/cos-knowledge.png',
    imageAlt: 'Knowledge graph with interconnected concept clusters',
    accent: 'var(--sys-secondary)',
    features: [
      { icon: 'hub', label: 'Knowledge Graph' },
      { icon: 'trending_up', label: 'Semantic Entropy' },
      { icon: 'link', label: 'Auto-Connections' },
    ],
  },
  {
    id: 'privacy',
    eyebrow: 'Privacy Architecture',
    heading: 'Your data.\nYour sovereignty.',
    body: 'Privacy isn\'t a feature toggle — it\'s the architectural foundation. Every piece of your intelligence stays under your control, encrypted and validated. The COS separates metacognition from execution so external models never touch your raw data.',
    image: '/images/landing/cos-privacy.png',
    imageAlt: 'Shield visualization with encrypted data streams',
    accent: 'var(--sys-tertiary)',
    features: [
      { icon: 'shield', label: 'Zero Trust' },
      { icon: 'lock', label: 'Local-First' },
      { icon: 'visibility_off', label: 'Data Isolation' },
    ],
  },
  {
    id: 'mcp',
    eyebrow: 'Model Context Protocol',
    heading: 'Universal\nintelligence bus.',
    body: 'Expose your private intelligence to any frontier model — Claude, GPT, Gemini — through a standardized interface. They can query your knowledge graph, run financial audits, or generate project briefings without ever storing your data.',
    image: '/images/landing/cos-mcp.png',
    imageAlt: 'API interface visualization with flowing data connections',
    accent: 'var(--sys-primary)',
    features: [
      { icon: 'api', label: 'Tool Discovery' },
      { icon: 'description', label: 'Resource Access' },
      { icon: 'terminal', label: 'Prompt Templates' },
    ],
  },
];

// ── Single animated story section ──
function StorySection({
  section,
  index,
}: {
  section: (typeof STORY_SECTIONS)[number];
  index: number;
}) {
  const ref = useRef<HTMLDivElement>(null);
  const isReversed = index % 2 !== 0;

  const { scrollYProgress } = useScroll({
    target: ref,
    offset: ['start end', 'end start'],
  });

  // Image: scale up from 0.85 → 1, float with parallax
  const imageScale = useTransform(scrollYProgress, [0, 0.4, 0.6], [0.85, 1, 1]);
  const imageY = useTransform(scrollYProgress, [0, 0.5, 1], [80, 0, -40]);
  const imageOpacity = useTransform(scrollYProgress, [0, 0.25, 0.75, 1], [0, 1, 1, 0.6]);

  // Text: slides in from the side
  const textX = useTransform(
    scrollYProgress,
    [0, 0.3, 0.7, 1],
    [isReversed ? -60 : 60, 0, 0, isReversed ? 30 : -30]
  );
  const textOpacity = useTransform(scrollYProgress, [0, 0.25, 0.75, 1], [0, 1, 1, 0.4]);

  // Accent line grows
  const lineWidth = useTransform(scrollYProgress, [0.1, 0.4], ['0%', '100%']);

  return (
    <div
      ref={ref}
      className={`${styles.storySection} ${isReversed ? styles.reversed : ''}`}
    >
      {/* ── Text column ── */}
      <motion.div className={styles.textCol} style={{ x: textX, opacity: textOpacity }}>
        <p className={styles.eyebrow} style={{ color: section.accent }}>
          {section.eyebrow}
        </p>

        <motion.div
          className={styles.accentLine}
          style={{ width: lineWidth, backgroundColor: section.accent }}
        />

        <h2 className={styles.sectionHeading}>
          {section.heading.split('\n').map((line, i) => (
            <span key={i} className={styles.headingLine}>
              {line}
            </span>
          ))}
        </h2>

        <p className={styles.sectionBody}>{section.body}</p>

        {/* Feature chips */}
        <div className={styles.featureRow}>
          {section.features.map((f, i) => (
            <motion.div
              key={f.label}
              className={styles.featureChip}
              initial={{ opacity: 0, y: 16 }}
              whileInView={{ opacity: 1, y: 0 }}
              viewport={{ once: true, amount: 0.8 }}
              transition={{ duration: 0.5, delay: i * 0.1, ease }}
            >
              <span
                className="material-symbols-outlined"
                style={{ fontSize: 18, color: section.accent }}
              >
                {f.icon}
              </span>
              <span>{f.label}</span>
            </motion.div>
          ))}
        </div>
      </motion.div>

      {/* ── Image column ── */}
      <motion.div
        className={styles.imageCol}
        style={{ scale: imageScale, y: imageY, opacity: imageOpacity }}
      >
        <div className={styles.imageGlow} style={{ background: `radial-gradient(circle, ${section.accent}22 0%, transparent 70%)` }} />
        <div className={styles.imageFrame}>
          <Image
            src={section.image}
            alt={section.imageAlt}
            width={600}
            height={600}
            className={styles.image}
            priority={index === 0}
          />
        </div>
      </motion.div>
    </div>
  );
}

// ── Main export ──
export default function ScrollStory() {
  return (
    <section className={styles.scrollStory}>
      {/* Section header */}
      <motion.div
        className={styles.storyHeader}
        initial={{ opacity: 0, y: 30 }}
        whileInView={{ opacity: 1, y: 0 }}
        viewport={{ once: true, amount: 0.5 }}
        transition={{ duration: 0.7, ease }}
      >
        <p className={styles.storyEyebrow}>How It Works</p>
        <h2 className={styles.storyTitle}>
          Architecture of a <span className={styles.storyTitleAccent}>second mind</span>
        </h2>
      </motion.div>

      {/* Story sections */}
      {STORY_SECTIONS.map((section, i) => (
        <StorySection key={section.id} section={section} index={i} />
      ))}
    </section>
  );
}
