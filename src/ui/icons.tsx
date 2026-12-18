const PATHS = {
  home: 'M3 11l9-8 9 8M5 10v10h14V10M10 20v-6h4v6',
  merge: 'M5 4v4a6 6 0 006 6h2m0 0l-3-3m3 3l-3 3M19 4v4a6 6 0 01-6 6M12 20h8',
  grid: 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z',
  pages: 'M8 3h9a2 2 0 012 2v12M5 7h9a2 2 0 012 2v10a2 2 0 01-2 2H7a2 2 0 01-2-2V7z',
  pen: 'M4 20l4-1 11-11-3-3L5 16l-1 4zM14 6l3 3',
  settings: 'M4 7h10M18 7h2M4 17h2M10 17h10M14 4v6M6 14v6',
  sun: 'M12 8a4 4 0 100 8 4 4 0 000-8zM12 2v2M12 20v2M4 12H2M22 12h-2M5 5l1.5 1.5M17.5 17.5L19 19M5 19l1.5-1.5M17.5 6.5L19 5',
  moon: 'M20 14.5A8 8 0 019.5 4 8 8 0 1020 14.5z',
  monitor: 'M3 5h18v11H3zM8 20h8M12 16v4',
  close: 'M6 6l12 12M18 6L6 18',
  check: 'M5 12.5l4.5 4.5L19 7.5',
  warning: 'M12 4l9 16H3zM12 10v4M12 17v.5',
  alert: 'M12 3a9 9 0 100 18 9 9 0 000-18zM12 8v5M12 16v.5',
  chevron: 'M6 9l6 6 6-6',
  sidebar: 'M4 5h16v14H4zM9 5v14',
  file: 'M7 3h7l5 5v13H7zM14 3v5h5',
  trash: 'M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3',
  info: 'M12 3a9 9 0 100 18 9 9 0 000-18zM12 11v5M12 8v.5',
  lock: 'M6 11h12v9H6zM8 11V8a4 4 0 018 0v3',
  eye: 'M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12zM12 9a3 3 0 100 6 3 3 0 000-6z',
  plus: 'M12 5v14M5 12h14',
  rotateLeft: 'M4 5v5h5M4.5 10A8 8 0 1112 20',
  rotateRight: 'M20 5v5h-5M19.5 10A8 8 0 1012 20',
  copy: 'M9 9h11v11H9zM5 15V4h11',
  undo: 'M9 6L4 11l5 5M4 11h10a6 6 0 010 12',
  redo: 'M15 6l5 5-5 5M20 11H10a6 6 0 000 12',
  search: 'M11 4a7 7 0 100 14 7 7 0 000-14zM16 16l5 5',
  zoomIn: 'M11 4a7 7 0 100 14 7 7 0 000-14zM16 16l5 5M8 11h6M11 8v6',
  zoomOut: 'M11 4a7 7 0 100 14 7 7 0 000-14zM16 16l5 5M8 11h6',
  fitWidth: 'M3 12h18M7 8l-4 4 4 4M17 8l4 4-4 4',
  fitPage: 'M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5',
  highlighter: 'M4 20h8M14 4l6 6-8 8-4 1-1-1 1-4zM13 5l6 6',
  eraser: 'M4 16l9-9 6 6-6 6H8zM9 11l6 6M12 19h8',
  line: 'M5 19L19 5',
  arrow: 'M5 19L19 5M10 5h9v9',
  square: 'M4 5h16v14H4z',
  circle: 'M12 4a8 8 0 100 16 8 8 0 000-16z',
  text: 'M5 6V4h14v2M12 4v16M9 20h6',
  cursor: 'M6 3l12 8-5 1.5L10 18z',
  save: 'M5 3h12l3 3v15H5zM8 3v6h8V3M8 21v-7h8v7',
  download: 'M12 4v11m0 0l-4-4m4 4l4-4M5 20h14',
  arrowUp: 'M12 19V5M6 11l6-6 6 6',
  arrowDown: 'M12 5v14M6 13l6 6 6-6',
  extract: 'M7 3h7l5 5v13H7zM14 3v5h5M10 15h6M13 12l3 3-3 3',
  open: 'M3 7h6l2 2h10v10H3zM3 7v12',
} as const;

export type IconName = keyof typeof PATHS;

interface IconProps {
  name: IconName;
  size?: number;
  title?: string;
}

export function Icon({ name, size = 20, title }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      role={title ? 'img' : undefined}
      aria-label={title}
      aria-hidden={title ? undefined : true}
      focusable="false"
    >
      <path d={PATHS[name]} />
    </svg>
  );
}
