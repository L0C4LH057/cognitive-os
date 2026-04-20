"use client";

import { useState, useEffect, useRef } from 'react';
import { motion } from 'framer-motion';
import { DomainBadge } from '@/components/ui/DomainBadge';
import { GlassCard } from '@/components/ui/GlassCard';
import { MaterialIcon } from '@/components/ui/MaterialIcon';
import { ApiClient } from '@/lib/api';
import type { DomainKey } from '@/lib/constants';

interface Message {
  id: string;
  role: 'user' | 'cos';
  content: string;
  domains?: DomainKey[];
  citations?: { label: string; icon: string }[];
  timestamp: string;
}

const INITIAL_MESSAGES: Message[] = [
  {
    id: '1',
    role: 'cos',
    content: 'Good evening, Oracle. I\'ve been processing your recent inputs. What would you like to explore?',
    timestamp: '18:30',
  },
  {
    id: '2',
    role: 'user',
    content: 'How is my project Alpha doing relative to the Q4 goals?',
    timestamp: '18:31',
  },
  {
    id: '3',
    role: 'cos',
    content: 'Project Alpha is tracking at 78% completion against your Q4 milestones. However, I\'ve detected a 23% budget overrun in the Operations room that may impact your timeline. The main bottleneck is the design review phase, which has been in progress for 12 days — 4 days beyond the estimated window.',
    domains: ['projects', 'goals', 'finance'],
    citations: [
      { label: 'Q4 Goals Doc', icon: 'description' },
      { label: 'Project Alpha Plan', icon: 'account_tree' },
      { label: 'Budget Sheet', icon: 'payments' },
    ],
    timestamp: '18:31',
  },
];

const SUGGESTED_QUESTIONS = [
  'What patterns have you noticed this week?',
  'Summarize my financial runway',
  'How are my goals progressing?',
  'What connections should I explore?',
];

export default function AskPage() {
  const [messages, setMessages] = useState<Message[]>(INITIAL_MESSAGES);
  const [input, setInput] = useState('');
  const [isTyping, setIsTyping] = useState(false);

  const handleSend = async () => {
    if (!input.trim() || isTyping) return;

    const userMsg: Message = {
      id: Date.now().toString(),
      role: 'user',
      content: input,
      timestamp: new Date().toLocaleTimeString('en-US', { hour: '2-digit', minute: '2-digit', hour12: false }),
    };

    setMessages((prev) => [...prev, userMsg]);
    setInput('');
    setIsTyping(true);

    // Initial placeholder for COS response
    const cosResponseId = (Date.now() + 1).toString();
    const initialCosMsg: Message = {
      id: cosResponseId,
      role: 'cos',
      content: '',
      timestamp: new Date().toLocaleTimeString('en-US', { hour: '2-digit', minute: '2-digit', hour12: false }),
    };

    setMessages((prev) => [...prev, initialCosMsg]);

    try {
      let fullContent = '';
      await ApiClient.sendChatMessage(input, (chunk) => {
        fullContent += chunk;
        setMessages((prev) =>
          prev.map((m) =>
            m.id === cosResponseId ? { ...m, content: fullContent } : m
          )
        );
      });
    } catch (err) {
      console.error('Chat error', err);
      setMessages((prev) =>
        prev.map((m) =>
          m.id === cosResponseId 
            ? { ...m, content: 'Pardon me, Oracle. I encountered a synaptic fault. Please try again.' } 
            : m
        )
      );
    } finally {
      setIsTyping(false);
    }
  };

  return (
    <div className="max-w-4xl mx-auto flex flex-col h-[calc(100vh-8rem)]">
      {/* Header */}
      <motion.div
        className="mb-6 flex-shrink-0"
        initial={{ opacity: 0 }}
        animate={{ opacity: 1 }}
        transition={{ duration: 0.5 }}
      >
        <h1 className="text-3xl font-headline font-extrabold text-on-surface tracking-tighter mb-1">
          Ask<span className="text-primary">.</span>
        </h1>
        <p className="font-label text-xs text-on-surface-variant tracking-[0.1em] uppercase">
          Powered by your 847 nodes
        </p>
      </motion.div>

      {/* Messages */}
      <div className="flex-1 overflow-y-auto space-y-6 pr-2 pb-4 scrollbar-thin">
        {messages.map((msg, i) => (
          <motion.div
            key={msg.id}
            initial={{ opacity: 0, y: 10 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.4, delay: i * 0.05 }}
            className={`flex ${msg.role === 'user' ? 'justify-end' : 'justify-start'}`}
          >
            {msg.role === 'cos' ? (
              /* COS Message */
              <div className="max-w-[85%]">
                <div className="glass-panel rounded-2xl rounded-tl-sm p-6 relative overflow-hidden">
                  {/* Primary accent bar */}
                  <div className="absolute left-0 top-0 bottom-0 w-1 bg-primary opacity-60" />

                  {/* Domain badges */}
                  {msg.domains && msg.domains.length > 0 && (
                    <div className="flex gap-2 flex-wrap mb-4">
                      {msg.domains.map((d) => (
                        <DomainBadge key={d} domain={d} />
                      ))}
                    </div>
                  )}

                  <p className="font-body text-sm text-on-surface leading-relaxed">
                    {msg.content}
                  </p>

                  {/* Citations */}
                  {msg.citations && msg.citations.length > 0 && (
                    <div className="flex flex-wrap gap-2 mt-4 pt-4 border-t border-outline-variant/5">
                      {msg.citations.map((c, ci) => (
                        <button
                          key={ci}
                          className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-surface-bright/50 border border-outline-variant/10 font-label text-[11px] text-on-surface/60 hover:text-primary hover:border-primary/30 transition-all"
                        >
                          <MaterialIcon icon={c.icon} size={14} />
                          {c.label}
                        </button>
                      ))}
                    </div>
                  )}
                </div>
                <span className="text-[10px] text-on-surface/20 mt-1 ml-2 font-mono">{msg.timestamp}</span>
              </div>
            ) : (
              /* User Message */
              <div className="max-w-[75%]">
                <div className="bg-primary/10 border border-primary/20 rounded-2xl rounded-tr-sm px-5 py-4">
                  <p className="font-body text-sm text-on-surface">{msg.content}</p>
                </div>
                <span className="text-[10px] text-on-surface/20 mt-1 mr-2 font-mono text-right block">{msg.timestamp}</span>
              </div>
            )}
          </motion.div>
        ))}
      </div>

      {/* Suggested questions */}
      <div className="flex-shrink-0 flex flex-wrap gap-2 mb-4">
        {SUGGESTED_QUESTIONS.map((q, i) => (
          <button
            key={i}
            onClick={() => setInput(q)}
            className="px-4 py-2 rounded-full glass-panel text-xs font-body text-on-surface/50 hover:text-on-surface hover:bg-on-surface/10 transition-all"
          >
            {q}
          </button>
        ))}
      </div>

      {/* Input area */}
      <div className="flex-shrink-0 mb-4">
        <GlassCard variant="heavy" className="p-4 rounded-2xl">
          <div className="flex items-end gap-3">
            <button className="flex-shrink-0 w-10 h-10 rounded-xl bg-surface-bright/50 border border-outline-variant/10 flex items-center justify-center text-on-surface/40 hover:text-primary hover:border-primary/30 transition-all">
              <MaterialIcon icon="add" size={20} />
            </button>

            <textarea
              value={input}
              onChange={(e) => setInput(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' && !e.shiftKey) {
                  e.preventDefault();
                  handleSend();
                }
              }}
              placeholder="Query the Oracle..."
              className="flex-1 bg-transparent border-none text-sm text-on-surface font-body placeholder:text-on-surface/20 resize-none focus:outline-none focus:ring-0 min-h-[40px] max-h-[120px]"
              rows={1}
            />

            <button
              onClick={handleSend}
              disabled={isTyping}
              className={`flex-shrink-0 w-10 h-10 rounded-xl bg-primary text-on-primary flex items-center justify-center hover:bg-primary-dim transition-all shadow-[0_0_15px_rgba(171,163,255,0.3)] ${isTyping ? 'opacity-50 cursor-not-allowed' : ''}`}
            >
              <MaterialIcon icon={isTyping ? "hourglass_top" : "arrow_upward"} size={20} className={isTyping ? 'animate-spin' : ''} />
            </button>
          </div>
        </GlassCard>
      </div>
    </div>
  );
}
