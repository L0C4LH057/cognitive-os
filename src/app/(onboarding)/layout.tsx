export default function OnboardingLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <div className="hero-gradient min-h-screen flex items-center justify-center px-6 py-12 relative overflow-hidden">
      {/* Atmospheric */}
      <div className="absolute top-1/4 left-1/3 w-[500px] h-[500px] bg-primary/5 rounded-full blur-[120px] pointer-events-none" />
      <div className="absolute bottom-1/4 right-1/4 w-[400px] h-[400px] bg-secondary/3 rounded-full blur-[100px] pointer-events-none" />

      <div className="w-full max-w-xl relative z-10">{children}</div>
    </div>
  );
}
