"use client";

import { useIngestion } from '@/hooks/use-intelligence';
import { useRef } from 'react';
import { motion } from 'framer-motion';
import { GlassCard } from '@/components/ui/GlassCard';
import { DomainBadge } from '@/components/ui/DomainBadge';
import { MaterialIcon } from '@/components/ui/MaterialIcon';

function StatusDot({ status }: { status: string }) {
  const colors: Record<string, string> = {
    queued: 'bg-on-surface/20',
    reading: 'bg-secondary animate-pulse',
    classifying: 'bg-primary animate-pulse',
    extracting: 'bg-secondary animate-pulse',
    connecting: 'bg-primary animate-pulse',
    done: 'bg-domain-finance',
    failed: 'bg-red-500',
  };
  return <div className={`w-2.5 h-2.5 rounded-full ${colors[status] || 'bg-on-surface/20'}`} />;
}

export default function UploadPage() {
  const { history, upload, uploading } = useIngestion();
  const fileInputRef = useRef<HTMLInputElement>(null);

  const handleFileChange = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (file) {
      await upload(file);
    }
  };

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
          Ingestion Hub
        </h1>
        <p className="font-body text-on-surface-variant text-base">
          Feed the Oracle. Every byte becomes knowledge.
        </p>
      </motion.div>

      <div className="grid grid-cols-1 lg:grid-cols-12 gap-8">
        {/* Left: Drop zone + Log */}
        <div className="lg:col-span-7 space-y-8">
          {/* Drop Zone */}
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.5, delay: 0.1 }}
          >
            <input 
              type="file" 
              ref={fileInputRef} 
              className="hidden" 
              onChange={handleFileChange}
              accept=".pdf,.txt,.csv,.json,.md,.docx,.png,.jpg,.jpeg"
            />
            <div 
              onClick={() => fileInputRef.current?.click()}
              className={`glass-panel rounded-2xl p-12 border-dashed border-outline-variant/20 flex flex-col items-center justify-center text-center hover:border-primary/40 hover:bg-on-surface/5 transition-all duration-300 cursor-pointer group ${uploading ? 'opacity-50 cursor-wait' : ''}`}
            >
              <div className="w-20 h-20 rounded-full bg-primary/10 border border-primary/20 flex items-center justify-center mb-6 group-hover:bg-primary/20 transition-all">
                {uploading ? (
                  <div className="w-8 h-8 border-2 border-primary border-t-transparent rounded-full animate-spin" />
                ) : (
                  <MaterialIcon icon="cloud_upload" className="text-primary text-4xl" />
                )}
              </div>

              <h3 className="font-headline text-xl font-semibold text-on-surface mb-2">
                {uploading ? 'Uploading byte-payload...' : 'Drop files to ingest'}
              </h3>
              <p className="font-body text-sm text-on-surface-variant mb-4">
                or <span className="text-primary font-medium cursor-pointer">browse</span> your filesystem
              </p>

              <div className="flex flex-wrap gap-2 justify-center">
                {['PDF', 'TXT', 'CSV', 'JSON', 'MD', 'DOCX', 'PNG'].map((ext) => (
                  <span key={ext} className="px-2 py-1 rounded bg-surface-bright/50 border border-outline-variant/5 text-[10px] font-mono text-on-surface-variant">
                    .{ext}
                  </span>
                ))}
              </div>
            </div>
          </motion.div>

          {/* Neural Ingestion Log */}
          <div>
            <h3 className="font-headline text-lg font-semibold text-on-surface mb-4 flex items-center gap-2">
              <MaterialIcon icon="timeline" className="text-secondary" size={20} />
              Neural Ingestion Log
            </h3>

            <div className="space-y-4">
              {history.slice(0, 5).map((item, i) => (
                <motion.div
                  key={item.id}
                  initial={{ opacity: 0, y: 10 }}
                  animate={{ opacity: 1, y: 0 }}
                  transition={{ duration: 0.4 }}
                >
                  <GlassCard className="p-5">
                    <div className="flex items-start justify-between mb-3">
                      <div className="flex items-center gap-3">
                        <StatusDot status={item.status} />
                        <span className="font-body text-sm font-medium text-on-surface">
                          {item.filename}
                        </span>
                      </div>
                      <span className="font-label text-[10px] text-on-surface/30">
                        {item.processed_at ? new Date(item.processed_at).toLocaleTimeString() : 'Pending'}
                      </span>
                    </div>

                    <p className="font-body text-xs text-on-surface-variant mb-3">
                      {item.status === 'done' 
                        ? `Ingested: ${item.fact_count} facts, ${item.node_count} nodes, ${item.edge_count} edges.`
                        : item.error_message || `Pipeline status: ${item.status}...`}
                    </p>

                    <div className="flex items-center gap-2 flex-wrap">
                      {item.domain && <DomainBadge domain={item.domain} />}
                      {item.status === 'done' && (
                        <span className="px-2 py-1 rounded bg-surface-bright/50 border border-outline-variant/5 text-[10px] font-label text-on-surface/40">
                          Integrated into {item.domain || 'Global'} wing
                        </span>
                      )}
                    </div>
                  </GlassCard>
                </motion.div>
              ))}
              {history.length === 0 && (
                <p className="text-center text-on-surface/20 font-body text-sm p-8">No active ingestion logs.</p>
              )}
            </div>
          </div>
        </div>

        {/* Right: History */}
        <div className="lg:col-span-5">
          <h3 className="font-headline text-lg font-semibold text-on-surface mb-4 flex items-center gap-2">
            <MaterialIcon icon="history" className="text-on-surface-variant" size={20} />
            Ingestion History
          </h3>

          <GlassCard className="p-0 overflow-hidden">
            <table className="w-full text-xs">
              <thead>
                <tr className="border-b border-outline-variant/5">
                  <th className="text-left px-4 py-3 font-label text-on-surface-variant/60 tracking-wider uppercase font-medium">Source</th>
                  <th className="text-left px-4 py-3 font-label text-on-surface-variant/60 tracking-wider uppercase font-medium">Type</th>
                  <th className="text-left px-4 py-3 font-label text-on-surface-variant/60 tracking-wider uppercase font-medium hidden md:table-cell">Status</th>
                  <th className="text-right px-4 py-3 font-label text-on-surface-variant/60 tracking-wider uppercase font-medium">Date</th>
                </tr>
              </thead>
              <tbody>
                {history.map((row) => (
                  <tr key={row.id} className="border-b border-outline-variant/5 last:border-none hover:bg-on-surface/3 transition-colors">
                    <td className="px-4 py-3">
                      <div className="flex items-center gap-2">
                        <MaterialIcon 
                          icon={row.filename.endsWith('.pdf') ? 'picture_as_pdf' : 'description'} 
                          size={14} 
                          className="text-on-surface-variant" 
                        />
                        <span className="font-body text-on-surface/70 truncate max-w-[120px]">{row.filename}</span>
                      </div>
                    </td>
                    <td className="px-4 py-3 font-body text-on-surface/50">
                      {row.filename.split('.').pop()?.toUpperCase() || 'DATA'}
                    </td>
                    <td className="px-4 py-3 hidden md:table-cell">
                      <span className={`inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[10px] font-medium ${
                        row.status === 'done'
                          ? 'bg-domain-finance/15 text-domain-finance'
                          : row.status === 'failed'
                            ? 'bg-red-500/15 text-red-500'
                            : 'bg-secondary/15 text-secondary'
                      }`}>
                        <StatusDot status={row.status} />
                        {row.status.charAt(0).toUpperCase() + row.status.slice(1)}
                      </span>
                    </td>
                    <td className="px-4 py-3 text-right font-mono text-on-surface/30">
                      {row.processed_at ? new Date(row.processed_at).toLocaleDateString(undefined, { month: 'short', day: 'numeric' }) : '-'}
                    </td>
                  </tr>
                ))}
                {history.length === 0 && (
                  <tr>
                    <td colSpan={4} className="px-4 py-8 text-center text-on-surface/20 font-body text-sm italic">
                      Chronicle empty.
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </GlassCard>
        </div>
      </div>
    </div>
  );
}
