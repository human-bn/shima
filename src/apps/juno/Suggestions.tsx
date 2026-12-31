import { type MouseEvent, useEffect, useRef, useState, type WheelEvent } from "react";
import { library } from "../../system/bridge";
import texts from "../../texts.json";

const { openLink } = library("juno");

/** Only searches of Google open, whatever the content of the frame says. */
export function searchOf(address: string): string | null {
  try {
    const { protocol, hostname, href } = new URL(address);
    return protocol === "https:" && /^(www\.)?google\.[a-z.]{2,6}$/.test(hostname) ? href : null;
  } catch {
    return null;
  }
}

/** The rules of the program forbid styles in a page. These are no part of the page, so they count. */
function dress(page: Document) {
  const view = page.defaultView as (Window & typeof globalThis) | null;
  if (!view) return;
  page.adoptedStyleSheets = [...page.querySelectorAll("style")].map(({ textContent }) => {
    const sheet = new view.CSSStyleSheet();
    sheet.replaceSync(textContent ?? "");
    return sheet;
  });
  for (const part of page.querySelectorAll<HTMLElement>("[style]")) part.style.cssText = part.getAttribute("style") ?? "";
}

/**
 * The search suggestions of Google, as Google draws them, in a locked frame. Nothing runs in it, and it gets
 * no clicks. A layer above it finds the link under the pointer.
 */
export function Suggestions({ drawn }: { drawn: string[] }) {
  const frame = useRef<HTMLIFrameElement>(null);
  const [height, setHeight] = useState(0);
  useEffect(() => {
    const part = frame.current;
    if (!part) return;
    const loaded = () => {
      const page = part.contentDocument;
      if (!page?.body?.childElementCount) return;
      dress(page);
      setHeight(page.body.scrollHeight);
    };
    part.addEventListener("load", loaded);
    loaded();
    return () => part.removeEventListener("load", loaded);
  }, []);
  const under = ({ clientX, clientY }: MouseEvent) => {
    const around = frame.current?.getBoundingClientRect();
    return around ? (frame.current?.contentDocument?.elementFromPoint(clientX - around.x, clientY - around.y) ?? null) : null;
  };
  const linkUnder = (event: MouseEvent) => {
    const link = under(event)?.closest("a");
    return link ? searchOf(link.href) : null;
  };
  const click = (event: MouseEvent) => {
    const address = linkUnder(event);
    if (address) void openLink(address);
  };
  const point = (event: MouseEvent<HTMLElement>) => {
    event.currentTarget.dataset.link = String(linkUnder(event) !== null);
  };
  const scroll = (event: WheelEvent) => {
    if (Math.abs(event.deltaX) <= Math.abs(event.deltaY)) return;
    for (let part = under(event); part; part = part.parentElement) if (part.scrollWidth > part.clientWidth) part.scrollLeft += event.deltaX;
  };
  return (
    <div className="suggestions" style={{ height }}>
      <iframe ref={frame} title={texts.chat.suggestions} tabIndex={-1} sandbox="allow-same-origin" referrerPolicy="no-referrer" srcDoc={`<!doctype html><meta name="color-scheme" content="light dark"><body style="margin:0;overflow:hidden">${drawn.join("")}`} />
      <div className="suggestions-cover" onClick={click} onMouseMove={point} onWheel={scroll} />
    </div>
  );
}
