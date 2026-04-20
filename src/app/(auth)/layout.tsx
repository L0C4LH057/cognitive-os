import Link from 'next/link';
import { ReactNode } from 'react';

export default function AuthLayout({ children }: { children: ReactNode }) {
  return (
    <div className="min-h-screen flex flex-col relative overflow-hidden bg-surface-dim">
      {/* Background Pulses */}
      <div className="absolute inset-0 z-0 pointer-events-none">
        <div className="absolute top-0 left-[-10%] w-[80vw] h-[80vw] rounded-full filter blur-[100px] opacity-15 bg-[radial-gradient(circle,_#aba3ff_0%,_transparent_70%)]" style={{ transform: 'translateY(-20%)' }}></div>
        <div className="absolute bottom-[-20%] right-[-10%] w-[80vw] h-[80vw] rounded-full filter blur-[100px] opacity-15 bg-[radial-gradient(circle,_#5aa7fc_0%,_transparent_70%)]"></div>
      </div>

      {/* Header */}
      <header className="fixed top-0 w-full z-50 bg-transparent flex justify-between items-center px-8 py-6 max-w-7xl mx-auto left-0 right-0">
        <Link href="/" className="flex items-center">
          <img src="/logo-transparent.png" alt="COS Logo" className="h-[20px] md:h-6 w-auto object-contain drop-shadow-lg logo-adaptive" />
        </Link>
        <div className="flex items-center space-x-6">
          <Link href="/support" className="text-on-surface-variant hover:text-on-surface transition-colors duration-300 font-label text-sm tracking-widest uppercase">
            Support
          </Link>
        </div>
      </header>

      {/* Page Content */}
      <main className="flex-grow flex items-center justify-center p-6 relative z-10 pt-24">
        {children}
      </main>

      {/* Footer */}
      <footer className="fixed bottom-0 w-full z-40 bg-transparent flex flex-row justify-between items-center px-12 py-8">
        <div className="font-body text-[11px] uppercase tracking-widest text-on-surface-variant/60">
          © 2024 COS. Your life, compiled.
        </div>
        <div className="flex space-x-6">
          <Link href="/privacy" className="font-body text-[11px] uppercase tracking-widest text-on-surface-variant/60 hover:text-primary transition-all opacity-80 hover:opacity-100">
            Privacy
          </Link>
          <Link href="/terms" className="font-body text-[11px] uppercase tracking-widest text-on-surface-variant/60 hover:text-primary transition-all opacity-80 hover:opacity-100">
            Terms
          </Link>
          <Link href="/security" className="font-body text-[11px] uppercase tracking-widest text-on-surface-variant/60 hover:text-primary transition-all opacity-80 hover:opacity-100">
            Security
          </Link>
        </div>
      </footer>
    </div>
  );
}
