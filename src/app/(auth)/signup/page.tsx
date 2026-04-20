import Link from 'next/link';
import { MaterialIcon } from '@/components/ui/MaterialIcon';

export default function SignupPage() {
  return (
    <div className="glass-nav rounded-2xl p-10 w-full max-w-md relative overflow-hidden shadow-[0_20px_40px_rgba(0,0,0,0.4)] border border-outline-variant/10">
      {/* Subtle highlight top edge */}
      <div className="absolute top-0 left-0 right-0 h-px bg-gradient-to-r from-transparent via-primary/30 to-transparent"></div>
      
      <div className="mb-10 text-center relative z-10">
        <h1 className="font-headline text-3xl font-bold tracking-tight text-on-surface mb-3">
          Initiate your compiled life.
        </h1>
        <p className="font-body text-sm text-on-surface-variant tracking-wide">
          Create your secure, local instance.
        </p>
      </div>

      <form className="space-y-6 relative z-10">
        {/* Full Name */}
        <div>
          <label className="block font-label text-[11px] uppercase tracking-widest text-on-surface-variant mb-2 ml-1" htmlFor="fullName">
            Full Name
          </label>
          <div className="relative">
            <MaterialIcon 
              icon="person" 
              className="absolute left-4 top-1/2 -translate-y-1/2 text-on-surface-variant" 
              size={20}
            />
            <input 
              className="w-full bg-surface-container-low border border-outline-variant/30 text-on-surface rounded-xl py-3 pl-12 pr-4 focus:outline-none focus:border-primary/50 focus:ring-1 focus:ring-primary/50 focus:shadow-[0_0_15px_rgba(171,163,255,0.2)] transition-all font-body text-sm" 
              id="fullName" 
              placeholder="Enter your full name" 
              type="text"
            />
          </div>
        </div>

        {/* Email */}
        <div>
          <label className="block font-label text-[11px] uppercase tracking-widest text-on-surface-variant mb-2 ml-1" htmlFor="email">
            Email
          </label>
          <div className="relative">
            <MaterialIcon 
              icon="mail" 
              className="absolute left-4 top-1/2 -translate-y-1/2 text-on-surface-variant" 
              size={20}
            />
            <input 
              className="w-full bg-surface-container-low border border-outline-variant/30 text-on-surface rounded-xl py-3 pl-12 pr-4 focus:outline-none focus:border-primary/50 focus:ring-1 focus:ring-primary/50 focus:shadow-[0_0_15px_rgba(171,163,255,0.2)] transition-all font-body text-sm" 
              id="email" 
              placeholder="Enter your email address" 
              type="email"
            />
          </div>
        </div>

        {/* Password */}
        <div>
          <label className="block font-label text-[11px] uppercase tracking-widest text-on-surface-variant mb-2 ml-1" htmlFor="password">
            Create Password
          </label>
          <div className="relative">
            <MaterialIcon 
              icon="lock" 
              className="absolute left-4 top-1/2 -translate-y-1/2 text-on-surface-variant" 
              size={20}
            />
            <input 
              className="w-full bg-surface-container-low border border-outline-variant/30 text-on-surface rounded-xl py-3 pl-12 pr-4 focus:outline-none focus:border-primary/50 focus:ring-1 focus:ring-primary/50 focus:shadow-[0_0_15px_rgba(171,163,255,0.2)] transition-all font-body text-sm" 
              id="password" 
              placeholder="Create a strong password" 
              type="password"
            />
          </div>
        </div>

        {/* CTA */}
        <div className="pt-4">
          <button 
            className="w-full bg-primary/10 hover:bg-primary/20 border border-primary/30 text-primary font-headline font-bold py-4 rounded-xl transition-all duration-300 flex items-center justify-center space-x-2 shadow-[0_0_15px_rgba(171,163,255,0.1)] hover:shadow-[0_0_25px_rgba(171,163,255,0.2)]" 
            type="button"
          >
            <span>Begin Initialization</span>
            <MaterialIcon icon="arrow_forward" size={20} />
          </button>
        </div>
      </form>

      <div className="mt-8 flex flex-col items-center justify-center space-y-4 relative z-10">
        <p className="font-label text-[11px] text-on-surface-variant/60 uppercase tracking-widest flex items-center space-x-2">
          <MaterialIcon icon="shield" size={16} />
          <span>Private. Local. Yours alone.</span>
        </p>
        <div className="w-full h-px bg-outline-variant/20"></div>
        <p className="font-body text-sm text-on-surface-variant">
          Already initialized?{' '}
          <Link className="text-primary hover:text-primary-dim font-medium transition-colors" href="/login">
            Return to login
          </Link>
        </p>
      </div>
    </div>
  );
}
