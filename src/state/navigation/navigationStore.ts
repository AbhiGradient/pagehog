import { create } from 'zustand';

import type { IconName } from '../../ui/icons';

export type RouteId = 'home' | 'view' | 'organize' | 'annotate' | 'merge' | 'nup' | 'settings';

export interface RouteInfo {
  id: RouteId;
  label: string;
  icon: IconName;
  description: string;
  tool?: boolean;
}

export const ROUTES: RouteInfo[] = [
  { id: 'home', label: 'Home', icon: 'home', description: 'Overview and recent documents' },
  {
    id: 'view',
    label: 'Viewer',
    icon: 'eye',
    description: 'Read a PDF with zoom, thumbnails and search.',
    tool: true,
  },
  {
    id: 'organize',
    label: 'Organize',
    icon: 'pages',
    description: 'Reorder, rotate, duplicate, delete and extract pages visually.',
    tool: true,
  },
  {
    id: 'annotate',
    label: 'Annotate',
    icon: 'pen',
    description: 'Draw, highlight and add text on top of a document.',
    tool: true,
  },
  {
    id: 'merge',
    label: 'Merge',
    icon: 'merge',
    description: 'Combine several PDFs into one, in the order you choose.',
    tool: true,
  },
  {
    id: 'nup',
    label: 'N-up',
    icon: 'grid',
    description: 'Place several pages on one sheet with exact margins and spacing.',
    tool: true,
  },
  { id: 'settings', label: 'Settings', icon: 'settings', description: 'Appearance and data' },
];

export const TOOL_ROUTES = ROUTES.filter((route) => route.tool);

export function routeById(id: RouteId): RouteInfo {
  return ROUTES.find((route) => route.id === id) ?? ROUTES[0]!;
}

interface NavigationState {
  route: RouteId;
  navigate: (route: RouteId) => void;
}

export const useNavigationStore = create<NavigationState>((set) => ({
  route: 'home',
  navigate: (route) => set({ route }),
}));
