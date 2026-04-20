import Link from 'next/link';
import { MaterialIcon } from '@/components/ui/MaterialIcon';

export default function LoginPage() {
  return (
    <div className="glass-nav rounded-3xl p-10 w-full max-w-md flex flex-col gap-8 shadow-[0_20px_40px_rgba(0,0,0,0.4)] border border-outline-variant/10 relative overflow-hidden">
      {/* Subtle highlight top edge */}
      <div className="absolute top-0 left-0 right-0 h-px bg-gradient-to-r from-transparent via-primary/30 to-transparent"></div>
      
      {/* Header */}
      <div className="text-center relative z-10">
        <h1 className="font-headline text-3xl font-bold tracking-tight text-on-surface mb-2">
          Welcome back to the Oracle.
        </h1>
        <p className="font-body text-sm text-on-surface-variant tracking-wide">
          Authenticate to access your cognitive environment.
        </p>
      </div>

      {/* Form */}
      <form className="flex flex-col gap-6 relative z-10">
        <div className="flex flex-col gap-1.5">
          <label className="font-label text-[11px] uppercase tracking-widest text-on-surface-variant ml-1" htmlFor="email">
            Email
          </label>
          <input 
            className="w-full bg-surface-container-low border border-outline-variant/30 rounded-xl px-4 py-3 text-sm text-on-surface placeholder:text-on-surface-variant/50 focus:outline-none focus:ring-1 focus:ring-primary/50 focus:border-primary/50 focus:shadow-[0_0_15px_rgba(171,163,255,0.2)] transition-all duration-300" 
            id="email" 
            placeholder="enter@theoracle.com" 
            type="email"
          />
        </div>

        <div className="flex flex-col gap-1.5">
          <div className="flex justify-between items-center ml-1">
            <label className="font-label text-[11px] uppercase tracking-widest text-on-surface-variant" htmlFor="password">
              Password
            </label>
            <Link className="font-label text-[11px] text-primary hover:text-primary-dim transition-colors" href="#">
              Forgot?
            </Link>
          </div>
          <div className="relative">
            <input 
              className="w-full bg-surface-container-low border border-outline-variant/30 rounded-xl px-4 py-3 text-sm text-on-surface placeholder:text-on-surface-variant/50 focus:outline-none focus:ring-1 focus:ring-primary/50 focus:border-primary/50 focus:shadow-[0_0_15px_rgba(171,163,255,0.2)] transition-all duration-300 pr-10" 
              id="password" 
              placeholder="••••••••" 
              type="password"
            />
            <MaterialIcon 
              icon="visibility" 
              className="absolute right-4 top-1/2 -translate-y-1/2 text-on-surface-variant/50 cursor-pointer hover:text-on-surface transition-colors" 
              size={20}
            />
          </div>
        </div>

        <button 
          className="mt-2 w-full bg-primary hover:bg-primary-dim text-on-primary font-headline font-semibold rounded-xl py-3.5 transition-all duration-300 shadow-[0_0_20px_rgba(171,163,255,0.2)] hover:shadow-[0_0_25px_rgba(171,163,255,0.4)]" 
          type="button"
        >
          Enter
        </button>
      </form>

      {/* Divider */}
      <div className="flex items-center gap-4 relative z-10">
        <div className="flex-1 h-[1px] bg-gradient-to-r from-transparent via-outline-variant/50 to-transparent"></div>
        <span className="font-label text-[10px] text-on-surface-variant uppercase tracking-widest">Or continue with</span>
        <div className="flex-1 h-[1px] bg-gradient-to-r from-transparent via-outline-variant/50 to-transparent"></div>
      </div>

      {/* Social Auth */}
      <div className="flex gap-4 justify-center relative z-10">
        <button className="flex-1 bg-on-surface/5 hover:bg-on-surface/10 active:bg-on-surface/5 border border-outline-variant/10 transition-colors duration-300 rounded-xl py-3 flex items-center justify-center gap-2 group">
          <img alt="Google" className="w-5 h-5 opacity-80 group-hover:opacity-100 transition-opacity" src="https://lh3.googleusercontent.com/aida-public/AB6AXuDe2JnTz1awMOei2EfTNXRs-DdHGU5qu-Ocpa-dxzs3cGSiMwPukqeoYEi58h57oJT-588iCZGEeIzU7HvtOWp0KehPCdzqZrrivyxCTMqle9RbKJbq3Tm41LZmqg61pNx4IIj5S7GARfQPJ8milQyWrNekN5XM7jOlyzMI8SQ_1pqHEj0w8rq51tENi1gyU1IyBLsVspiJnofa018-yxlg765unENEhWaUiQ7hIiXlu5Qw2PyZE_PgRbNZJKRWxyhfKgEmYSwOeBd8"/>
          <span className="font-label text-xs font-semibold text-on-surface-variant group-hover:text-on-surface transition-colors">Google</span>
        </button>
        <button className="flex-1 bg-on-surface/5 hover:bg-on-surface/10 active:bg-on-surface/5 border border-outline-variant/10 transition-colors duration-300 rounded-xl py-3 flex items-center justify-center gap-2 group">
          <img alt="GitHub" className="w-5 h-5 filter invert opacity-80 group-hover:opacity-100 transition-opacity" src="https://lh3.googleusercontent.com/aida-public/AB6AXuBaBMe3i0XppQY5_9fPhnW44YdDGakUaH6zq2wrnTeNHiH0Jkk_PWesQduRlPSFc-3cCVxIrDWimZI4av7xi9I6cAtKWk-l2LHRgUPZJzPb-tFSbwwFl8oxiRbUHJsdO28c16Mh9x7eNHkeZT67aAWBT8thCCXoi704_YKh7ACX14UBvOsYHJ6su6pVRCSEAbNexjLpE-31M_WzLqEZCCec5TJwDKjVg1XKVnlIQiyccDztLRylslZHTEr_DbJpQNz5hlRoiLt-UdRN"/>
          <span className="font-label text-xs font-semibold text-on-surface-variant group-hover:text-on-surface transition-colors">Github</span>
        </button>
      </div>

      {/* Footer Link */}
      <div className="text-center mt-2 relative z-10">
        <p className="font-body text-sm text-on-surface-variant">
          New to the system?{' '}
          <Link className="text-primary hover:text-primary-dim font-medium transition-colors" href="/signup">
            Initialize Access
          </Link>
        </p>
      </div>
    </div>
  );
}
