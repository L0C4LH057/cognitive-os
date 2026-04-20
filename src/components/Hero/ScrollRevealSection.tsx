'use client';

import { motion } from 'framer-motion';
import styles from './Hero.module.css';

const REVEAL_ITEMS = [
  {
    icon: 'psychology',
    title: 'Externalize your intelligence',
    description:
      'Ingest articles, notes, and raw ideas into a living knowledge graph that surfaces connections you\'d never find alone.',
  },
  {
    icon: 'hub',
    title: 'Six domains, one mind',
    description:
      'Goals, Finance, Projects, People, Personal, and Knowledge — every dimension of your life, unified in a single cognitive architecture.',
  },
  {
    icon: 'shield',
    title: 'Privacy as architecture',
    description:
      'Your data never leaves your control. Privacy isn\'t a feature toggle — it\'s the foundation the entire system is built on.',
  },
];

const cardVariants = {
  offscreen: { opacity: 0, y: 40 },
  onscreen: (i: number) => ({
    opacity: 1,
    y: 0,
    transition: {
      duration: 0.6,
      delay: i * 0.15,
      ease: [0.25, 0.46, 0.45, 0.94] as [number, number, number, number],
    },
  }),
};

export default function ScrollRevealSection() {
  return (
    <section id="intelligence" className={styles.revealSection}>
      <motion.div
        className={styles.revealGrid}
        initial="offscreen"
        whileInView="onscreen"
        viewport={{ once: true, amount: 0.2 }}
      >
        {REVEAL_ITEMS.map((item, i) => (
          <motion.div
            key={item.title}
            className={styles.revealCard}
            custom={i}
            variants={cardVariants}
          >
            <div className={styles.revealIcon}>
              <span className="material-symbols-outlined">{item.icon}</span>
            </div>
            <h3 className={styles.revealTitle}>{item.title}</h3>
            <p className={styles.revealDescription}>{item.description}</p>
          </motion.div>
        ))}
      </motion.div>
    </section>
  );
}
