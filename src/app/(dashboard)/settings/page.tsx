'use client';

import { useState } from 'react';
import { motion } from 'framer-motion';
import { MaterialIcon } from '@/components/ui/MaterialIcon';
import { GlassCard } from '@/components/ui/GlassCard';

function Toggle({ id, defaultChecked = false }: { id: string; defaultChecked?: boolean }) {
  const [checked, setChecked] = useState(defaultChecked);
  return (
    <button
      id={id}
      role="switch"
      aria-checked={checked}
      onClick={() => setChecked(!checked)}
      className={`relative inline-flex h-6 w-12 flex-shrink-0 cursor-pointer rounded-full border transition-colors duration-300 ease-in-out ${
        checked ? 'bg-primary border-primary/30' : 'bg-surface-bright border-outline-variant/10'
      }`}
    >
      <span
        className={`pointer-events-none inline-block h-5 w-5 rounded-full bg-white shadow-lg transform transition-transform duration-300 ease-in-out ${
          checked ? 'translate-x-6' : 'translate-x-0.5'
        } mt-[1px]`}
      />
    </button>
  );
}

export default function SettingsPage() {
  return (
    <div className="max-w-5xl mx-auto">
      {/* Header */}
      <motion.div
        className="mb-12"
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.6 }}
      >
        <h1 className="text-4xl md:text-5xl font-headline font-extrabold text-on-surface tracking-tighter mb-2">
          Configuration
        </h1>
        <p className="font-label text-sm text-on-surface-variant tracking-[0.05em] uppercase">
          System Parameters & Identity
        </p>
      </motion.div>

      <div className="grid grid-cols-1 lg:grid-cols-12 gap-8">
        {/* Left: Profile & Sources */}
        <div className="lg:col-span-4 space-y-8">
          {/* Profile Card */}
          <motion.div initial={{ opacity: 0, y: 20 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: 0.1 }}>
            <GlassCard className="p-6 relative overflow-hidden">
              <div className="absolute top-0 right-0 p-4 opacity-10">
                <MaterialIcon icon="fingerprint" className="text-6xl" />
              </div>
              <div className="flex flex-col items-center text-center relative z-10">
                <div className="relative mb-4">
                  <div className="w-24 h-24 rounded-full border-2 border-primary/30 bg-linear-to-br from-primary/20 to-secondary/20 flex items-center justify-center">
                    <span className="text-3xl font-bold text-on-surface font-headline">AM</span>
                  </div>
                  <button className="absolute bottom-0 right-0 bg-surface-bright text-on-surface p-1.5 rounded-full border border-outline-variant/10 hover:bg-primary hover:text-on-primary transition-colors">
                    <MaterialIcon icon="edit" filled size={14} />
                  </button>
                </div>
                <h2 className="text-xl font-headline font-semibold text-on-surface mb-1">Alex Mercer</h2>
                <p className="text-xs font-label text-on-surface-variant tracking-wider">
                  alex.mercer@obsidian.net
                </p>
                <div className="w-full h-px bg-on-surface/5 my-6" />
                <div className="w-full flex justify-between items-center text-sm">
                  <span className="text-on-surface-variant">Account Status</span>
                  <span className="text-secondary flex items-center gap-1 text-xs font-medium bg-secondary/10 px-2 py-1 rounded-full border border-secondary/20">
                    <span className="w-1.5 h-1.5 rounded-full bg-secondary animate-pulse" />
                    Active
                  </span>
                </div>
              </div>
            </GlassCard>
          </motion.div>

          {/* Connected Sources */}
          <motion.div initial={{ opacity: 0, y: 20 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: 0.2 }}>
            <GlassCard className="p-6">
              <h3 className="text-sm font-label text-on-surface-variant tracking-[0.05em] uppercase mb-6 flex items-center gap-2">
                <MaterialIcon icon="hub" size={16} />
                Data Inlets
              </h3>
              <div className="space-y-4">
                {[
                  { name: 'Drive Nexus', icon: 'cloud', color: 'text-primary', status: 'Connected', connected: true },
                  { name: 'Comms Relay', icon: 'mail', color: 'text-secondary', status: 'Not configured', connected: false },
                  { name: 'Social Stream', icon: 'chat', color: 'text-domain-finance', status: 'Not configured', connected: false },
                ].map((source) => (
                  <div
                    key={source.name}
                    className="flex items-center justify-between p-3 rounded-xl bg-surface-bright/50 border border-outline-variant/5 hover:bg-surface-bright transition-colors"
                  >
                    <div className="flex items-center gap-3">
                      <div className="w-8 h-8 rounded-lg bg-surface-dim flex items-center justify-center border border-outline-variant/5">
                        <MaterialIcon icon={source.icon} filled className={`${source.color} text-sm`} size={16} />
                      </div>
                      <div>
                        <p className="text-sm font-medium text-on-surface">{source.name}</p>
                        <p className="text-[10px] text-on-surface-variant">{source.status}</p>
                      </div>
                    </div>
                    <button className={`text-xs font-medium transition-colors px-3 py-1 rounded-full border ${
                      source.connected
                        ? 'text-error hover:text-error-dim border-transparent'
                        : 'text-primary hover:text-primary-dim bg-primary/10 border-primary/20'
                    }`}>
                      {source.connected ? 'Revoke' : 'Connect'}
                    </button>
                  </div>
                ))}
              </div>
            </GlassCard>
          </motion.div>
        </div>

        {/* Right: Settings */}
        <div className="lg:col-span-8 space-y-8">
          {/* Cognitive Parameters */}
          <motion.div initial={{ opacity: 0, y: 20 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: 0.15 }}>
            <GlassCard className="p-6 lg:p-8">
              <div className="flex items-center gap-3 mb-8">
                <div className="p-2 rounded-lg bg-primary/10 border border-primary/20">
                  <MaterialIcon icon="psychology" className="text-primary" />
                </div>
                <h3 className="text-lg font-headline font-semibold text-on-surface">
                  Cognitive Parameters
                </h3>
              </div>
              <div className="space-y-8">
                {/* Slider */}
                <div>
                  <div className="flex justify-between items-end mb-4">
                    <div>
                      <p className="text-sm font-medium text-on-surface">Synthesis Confidence Threshold</p>
                      <p className="text-xs text-on-surface-variant mt-1 max-w-md">
                        Determines the certainty required before the Oracle formulates a conclusion.
                      </p>
                    </div>
                    <span className="text-primary font-mono text-sm bg-primary/10 px-2 py-1 rounded-lg border border-primary/20">
                      0.85
                    </span>
                  </div>
                  <input
                    type="range"
                    min="0"
                    max="100"
                    defaultValue={85}
                    className="w-full accent-primary h-1 bg-surface-bright rounded-full appearance-none cursor-pointer"
                  />
                  <div className="flex justify-between text-[10px] text-on-surface-variant mt-2 font-mono uppercase">
                    <span>Loose (0.1)</span>
                    <span>Strict (1.0)</span>
                  </div>
                </div>

                <div className="w-full h-px bg-on-surface/5" />

                {/* Toggles */}
                <div className="space-y-6">
                  <div className="flex items-center justify-between">
                    <div>
                      <p className="text-sm font-medium text-on-surface">Continuous Background Ingestion</p>
                      <p className="text-xs text-on-surface-variant mt-1">Allow the system to index connected sources passively.</p>
                    </div>
                    <Toggle id="toggle-ingestion" defaultChecked />
                  </div>
                  <div className="flex items-center justify-between">
                    <div>
                      <p className="text-sm font-medium text-on-surface">Semantic Strict Matching</p>
                      <p className="text-xs text-on-surface-variant mt-1">Force exact terminology mapping across domains.</p>
                    </div>
                    <Toggle id="toggle-strict" />
                  </div>
                </div>
              </div>
            </GlassCard>
          </motion.div>

          {/* Developer Protocol */}
          <motion.div initial={{ opacity: 0, y: 20 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: 0.25 }}>
            <GlassCard className="p-6 lg:p-8">
              <div className="flex items-center gap-3 mb-8">
                <div className="p-2 rounded-lg bg-surface-bright border border-outline-variant/10">
                  <MaterialIcon icon="terminal" className="text-on-surface-variant" />
                </div>
                <h3 className="text-lg font-headline font-semibold text-on-surface">Developer Protocol</h3>
              </div>
              <div className="space-y-6">
                <div>
                  <label className="text-xs font-label text-on-surface-variant tracking-[0.05em] uppercase mb-2 block">
                    Local MCP Server Endpoint
                  </label>
                  <div className="flex">
                    <input
                      readOnly
                      value="http://localhost:8080/v1/mcp"
                      className="bg-surface-dim border border-outline-variant/10 rounded-l-xl px-4 py-2 text-sm text-on-surface w-full font-mono focus:outline-none"
                    />
                    <button className="bg-surface-bright border-y border-r border-outline-variant/10 rounded-r-xl px-4 py-2 text-on-surface hover:text-primary transition-colors">
                      <MaterialIcon icon="content_copy" size={16} />
                    </button>
                  </div>
                </div>
                <div>
                  <label className="text-xs font-label text-on-surface-variant tracking-[0.05em] uppercase mb-2 block">
                    Oracle API Key
                  </label>
                  <div className="flex">
                    <input
                      readOnly
                      type="password"
                      value="obsidian_sk_9a8b7c6d5e4f3g2h1i0"
                      className="bg-surface-dim border border-outline-variant/10 rounded-l-xl px-4 py-2 text-sm text-on-surface w-full font-mono focus:outline-none"
                    />
                    <button className="bg-surface-bright border-y border-r border-outline-variant/10 px-4 py-2 text-on-surface hover:text-primary transition-colors">
                      <MaterialIcon icon="visibility" size={16} />
                    </button>
                    <button className="bg-surface-bright border-y border-r border-outline-variant/10 rounded-r-xl px-4 py-2 text-on-surface hover:text-primary transition-colors">
                      <MaterialIcon icon="autorenew" size={16} />
                    </button>
                  </div>
                  <p className="text-[10px] text-on-surface-variant mt-2">
                    Never share this key. It grants full access to your cognitive database.
                  </p>
                </div>
              </div>
            </GlassCard>
          </motion.div>

          {/* Security & Retention */}
          <motion.div initial={{ opacity: 0, y: 20 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: 0.3 }}>
            <GlassCard className="p-6 lg:p-8 relative overflow-hidden">
              <div className="absolute top-0 right-0 w-32 h-32 bg-error/5 rounded-full blur-3xl -mr-16 -mt-16" />
              <div className="flex items-center gap-3 mb-8 relative z-10">
                <div className="p-2 rounded-lg bg-error/10 border border-error/20">
                  <MaterialIcon icon="security" className="text-error" />
                </div>
                <h3 className="text-lg font-headline font-semibold text-on-surface">Security & Retention</h3>
              </div>
              <div className="space-y-6 relative z-10">
                <div className="flex items-center justify-between">
                  <div>
                    <p className="text-sm font-medium text-on-surface">Strict Local Storage</p>
                    <p className="text-xs text-on-surface-variant mt-1">Prevent any node telemetry from leaving the host machine.</p>
                  </div>
                  <Toggle id="toggle-local" defaultChecked />
                </div>
                <div className="w-full h-px bg-on-surface/5" />
                <div className="flex flex-col sm:flex-row gap-4 sm:items-center justify-between">
                  <div>
                    <p className="text-sm font-medium text-on-surface">Export Neural Map</p>
                    <p className="text-xs text-on-surface-variant mt-1">Download a full JSON dump of all nodes and connections.</p>
                  </div>
                  <button className="px-4 py-2 rounded-xl bg-surface-bright border border-outline-variant/10 text-sm font-medium hover:bg-on-surface/5 transition-colors flex items-center gap-2 whitespace-nowrap">
                    <MaterialIcon icon="download" size={16} />
                    Export Data
                  </button>
                </div>
                <div className="flex flex-col sm:flex-row gap-4 sm:items-center justify-between pt-4 mt-4 border-t border-error/10">
                  <div>
                    <p className="text-sm font-medium text-error">Purge Cognitive Core</p>
                    <p className="text-xs text-on-surface-variant mt-1">Irreversibly delete all nodes, connections, and insights.</p>
                  </div>
                  <button className="px-4 py-2 rounded-xl bg-error/10 border border-error/30 text-error text-sm font-medium hover:bg-error hover:text-on-surface transition-all duration-300 flex items-center gap-2 whitespace-nowrap">
                    <MaterialIcon icon="delete_forever" size={16} />
                    Initiate Purge
                  </button>
                </div>
              </div>
            </GlassCard>
          </motion.div>
        </div>
      </div>
    </div>
  );
}
