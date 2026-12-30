import type { ReactNode } from "react";

const drawings = {
  juno: (
    <>
      <rect x="4" y="5" width="16" height="14" rx="3" strokeDasharray="3.2 2.6" />
    </>
  ),
  math: (
    <>
      <path d="M3.5 13h3l3 6.5L13.5 4.5H21" />
    </>
  ),
  converter: (
    <>
      <path d="M4 8.5h14.5L15 5" />
      <path d="M20 15.5H5.5L9 19" />
    </>
  ),
  settings: (
    <>
      <circle cx="12" cy="12" r="3" />
      <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
    </>
  ),
  close: (
    <>
      <path d="M6 6l12 12M18 6 6 18" />
    </>
  ),
  add: <path d="M12 5v14M5 12h14" />,
  check: <path d="m5 12.5 4.5 4.5L19 7.5" />,
  down: <path d="m6 9 6 6 6-6" />,
  right: <path d="m9 6 6 6-6 6" />,
  undo: (
    <>
      <path d="M8.5 12.75 4 8.25l4.5-4.5" />
      <path d="M4 8.25h9.5a6 6 0 0 1 0 12H11" />
    </>
  ),
  redo: (
    <>
      <path d="M15.5 12.75 20 8.25l-4.5-4.5" />
      <path d="M20 8.25h-9.5a6 6 0 0 0 0 12H13" />
    </>
  ),
  graph: (
    <>
      <path d="M4 4v16h16" />
      <path d="M6.5 16.5c4.5 0 5-9.5 12-10.5" />
    </>
  ),
  warning: (
    <>
      <path d="M12 4.2 21 19.5H3Z" />
      <path d="M12 10v4.4M12 17v.01" />
    </>
  ),
  search: (
    <>
      <circle cx="11" cy="11" r="6.5" />
      <path d="m16 16 4 4" />
    </>
  ),
  show: (
    <>
      <path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12Z" />
      <circle cx="12" cy="12" r="3" />
    </>
  ),
} satisfies Record<string, ReactNode>;

export type IconName = keyof typeof drawings;

export function Icon({ name, small = false }: { name: IconName; small?: boolean }) {
  return (
    <svg className={small ? "icon small" : "icon"} viewBox="0 0 24 24" aria-hidden="true">
      {drawings[name]}
    </svg>
  );
}
