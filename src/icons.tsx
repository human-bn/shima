import type { ReactNode } from "react";

const drawings = {
  settings: (
    <>
      <circle cx="12" cy="12" r="3" />
      <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
    </>
  ),
  outside: <path d="M9 5H7a2.5 2.5 0 0 0-2.5 2.5V17A2.5 2.5 0 0 0 7 19.5h9.5A2.5 2.5 0 0 0 19 17v-2M13 4.5h6.5V11M19.5 4.5 11 13" />,
  delete: <path d="M5 7h14M9.5 7V4.8h5V7M6.8 7l.8 11.2a1.5 1.5 0 0 0 1.5 1.3h5.8a1.5 1.5 0 0 0 1.5-1.3L17.2 7M10.3 10.8v5M13.7 10.8v5" />,
  eye: (
    <>
      <path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12Z" />
      <circle cx="12" cy="12" r="3" />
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
  left: <path d="m15 6-6 6 6 6" />,
  minus: <path d="M5 12h14" />,
  home: (
    <>
      <path d="M4.5 11 12 4.5 19.5 11" />
      <path d="M6.5 9.8V19h11V9.8" />
    </>
  ),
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
  logo: (
    <>
      <rect x="4.5" y="4.5" width="15" height="15" rx="4.5" />
      <circle cx="12" cy="12" r="2.2" fill="currentColor" stroke="none" />
    </>
  ),
  move: <path className="move" d="M9 6.5v.01M15 6.5v.01M9 12v.01M15 12v.01M9 17.5v.01M15 17.5v.01" />,
  stop: <rect x="7" y="7" width="10" height="10" rx="1.5" fill="currentColor" stroke="none" />,
  copy: (
    <>
      <rect x="8.5" y="8.5" width="11" height="11" rx="2.5" />
      <path d="M15.5 8.5V7A2.5 2.5 0 0 0 13 4.5H7A2.5 2.5 0 0 0 4.5 7v6A2.5 2.5 0 0 0 7 15.5h1.5" />
    </>
  ),
  file: (
    <>
      <path d="M6.5 3.5H13L17.5 8v12.5h-11z" />
      <path d="M13 3.5V8h4.5" />
    </>
  ),
  upload: (
    <>
      <path d="M12 15V4M7.5 8.5 12 4l4.5 4.5" />
      <path d="M4 14v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4" />
    </>
  ),
  into: <path d="M4 12h15M13.5 6.5 19 12l-5.5 5.5" />,
  lock: (
    <>
      <rect x="5.5" y="10.5" width="13" height="9.5" rx="2.5" />
      <path d="M8.5 10.5V8a3.5 3.5 0 0 1 7 0v2.5" />
    </>
  ),
  folder: <path d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v7.5a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2Z" />,
  chats: <path d="M5 7h14M5 12h14M5 17h14" />,
  temporary: (
    <>
      <path d="M6 19.2V10.2a6 6 0 0 1 12 0v9l-2-1.4-2 1.4-2-1.4-2 1.4-2-1.4Z" />
      <path d="M10 10.2h.01M14 10.2h.01" />
    </>
  ),
  "new-chat": (
    <>
      <path d="M12 4.5H7A2.5 2.5 0 0 0 4.5 7v10A2.5 2.5 0 0 0 7 19.5h10a2.5 2.5 0 0 0 2.5-2.5v-5" />
      <path d="M18 3.9a1.5 1.5 0 0 1 2.1 2.1L13 13.1l-2.9.8.8-2.9Z" />
    </>
  ),
  globe: (
    <>
      <circle cx="12" cy="12" r="8.5" />
      <ellipse cx="12" cy="12" rx="4" ry="8.5" />
      <path d="M4.7 8.6h14.6M4.7 15.4h14.6" />
    </>
  ),
  retry: (
    <>
      <path d="M19 12a7 7 0 1 1-2.1-5" />
      <path d="M19.5 3.5v4.2h-4.2" />
    </>
  ),
  fork: (
    <>
      <circle cx="7" cy="5.8" r="2.3" />
      <circle cx="17" cy="5.8" r="2.3" />
      <circle cx="12" cy="18.2" r="2.3" />
      <path d="M7 8.1v1.4A2.5 2.5 0 0 0 9.5 12h5A2.5 2.5 0 0 0 17 9.5V8.1M12 12v3.9" />
    </>
  ),
  edit: <path d="M4.5 19.5l1-4.2L16 4.8a1.9 1.9 0 0 1 2.7 0l.5.5a1.9 1.9 0 0 1 0 2.7L8.7 18.5Z" />,
  send: <path d="M12 19V5M6 11l6-6 6 6" />,
  box: <rect x="4.5" y="4.5" width="15" height="15" rx="2.5" />,
  freeform: (
    <>
      <path d="M9.4 15.4C6 14.9 3.5 12.8 3.5 10.2 3.5 6.9 7.3 4.3 12 4.3s8.5 2.6 8.5 5.9-3.8 5.9-8.5 5.9" />
      <circle cx="9.9" cy="15.9" r="1.9" />
      <path d="M8.6 17.4c-1 .6-1.6 1.4-1.6 2.6" />
    </>
  ),
  screen: (
    <>
      <rect x="3" y="4" width="18" height="12.5" rx="2" />
      <path d="M9 20h6M12 16.5V20" />
    </>
  ),
} satisfies Record<string, ReactNode>;

export type IconName = keyof typeof drawings;

/** The parts of a drawing that an app states itself. */
export type Drawing = [tag: "path" | "rect" | "circle", values: Record<string, string | number>][];

export function AppIcon({ drawing }: { drawing: Drawing }) {
  return (
    <svg className="icon" viewBox="0 0 24 24" aria-hidden="true">
      {drawing.map(([Part, values], index) => (
        <Part key={index} {...values} />
      ))}
    </svg>
  );
}

export function Icon({ name, small = false }: { name: IconName; small?: boolean }) {
  return (
    <svg className={small ? "icon small" : "icon"} viewBox="0 0 24 24" aria-hidden="true">
      {drawings[name]}
    </svg>
  );
}
