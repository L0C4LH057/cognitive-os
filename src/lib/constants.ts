// SACRED Domain Configuration
export const SACRED_DOMAINS = {
  goals: {
    key: 'goals',
    label: 'Goals',
    color: '#7F77DD',
    icon: 'target',
    description: 'Strategic Trajectory',
    subtitle: 'Map milestones, track velocity, and adjust vectors towards your ultimate objectives.',
  },
  finance: {
    key: 'finance',
    label: 'Finance',
    color: '#1D9E75',
    icon: 'payments',
    description: 'Capital Fluidity',
    subtitle: 'Real-time holistic view of assets, burn rates, and algorithmic wealth projections.',
  },
  projects: {
    key: 'projects',
    label: 'Projects',
    color: '#D85A30',
    icon: 'account_tree',
    description: 'Tactical Execution',
    subtitle: 'Break down complex endeavors into atomic tasks with autonomous dependency tracking.',
  },
  people: {
    key: 'people',
    label: 'People',
    color: '#D4537E',
    icon: 'groups',
    description: 'Network Topology',
    subtitle: 'Visualize relationships, communication frequency, and synthesize social context.',
  },
  personal: {
    key: 'personal',
    label: 'Personal',
    color: '#EF9F27',
    icon: 'person_pin',
    description: 'Biometric State',
    subtitle: 'Correlate health metrics with cognitive output to optimize your biological substrate.',
  },
  knowledge: {
    key: 'knowledge',
    label: 'Knowledge',
    color: '#378ADD',
    icon: 'menu_book',
    description: 'Information Graph',
    subtitle: 'A dynamic neural net of ingested articles, notes, and epiphanies, automatically linked.',
  },
} as const;

export type DomainKey = keyof typeof SACRED_DOMAINS;

// Primary navigation tabs
export const PRIMARY_NAV_ITEMS = [
  { href: '/home', label: 'Home', icon: 'home' },
  { href: '/brain', label: 'Brain', icon: 'psychology' },
  { href: '/upload', label: 'Upload', icon: 'cloud_upload' },
  { href: '/ask', label: 'Ask', icon: 'chat_bubble' },
  { href: '/settings', label: 'Settings', icon: 'settings' },
] as const;

// Mobile bottom navigation
export const BOTTOM_NAV_ITEMS = [
  { href: '/home', label: 'Home', icon: 'home' },
  { href: '/brain', label: 'Brain', icon: 'psychology' },
  { href: '/upload', label: 'Upload', icon: 'add_circle' },
  { href: '/ask', label: 'Ask', icon: 'chat_bubble' },
  { href: '/settings', label: 'Profile', icon: 'person' },
] as const;

// Landing page nav
export const LANDING_NAV_ITEMS = [
  { href: '#intelligence', label: 'Intelligence' },
  { href: '#domains', label: 'Domains' },
  { href: '#security', label: 'Security' },
  { href: '#philosophy', label: 'Philosophy' },
] as const;
