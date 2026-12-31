import { type ReactNode, useEffect, useLayoutEffect, useRef, useState } from "react";
import "./settings.css";
import { appOf, type Facts, nameOf, type Provider } from "../apps";
import { AppIcon, Icon } from "../icons";
import look from "../look.json";
import { Button } from "../parts";
import { GENERAL } from "../state";
import texts from "../texts.json";
import { AppTab } from "./AppTab";
import { General } from "./General";

interface Props {
  facts: Facts;
  /** Whether the user can see the settings. */
  open: boolean;
  tab: string;
  item: string | null;
  onTab: (tab: string) => void;
  onDone: () => void;
  /** Asks before a key is deleted, or everything. */
  onDelete: (key: Provider | null) => void;
}

export function Settings({ facts, open, tab, item, onTab, onDone, onDelete }: Props) {
  const tabs = [GENERAL, ...facts.settings.apps];
  return (
    <div className="settings-view">
      <header>
        <span className="title">{texts.settings}</span>
        <Button look="done" onPress={onDone}>
          {texts.done}
        </Button>
      </header>
      <div className="settings-body">
        <div className="tabs" role="tablist" aria-label={texts["settings-for"]}>
          {tabs.map((id) => {
            const icon = appOf(id)?.about.icon;
            return (
              <button key={id} type="button" className="part tab" role="tab" aria-selected={id === tab} onClick={() => onTab(id)}>
                {icon ? <AppIcon drawing={icon} /> : <Icon name="settings" />}
                <span className="tab-name">{id === GENERAL ? texts.general : nameOf(id)}</span>
              </button>
            );
          })}
        </div>
        <div className="pages">
          {tabs.map((id) => (
            <Page key={id} seen={id === tab} item={id === tab ? item : null}>
              {id === GENERAL ? <General facts={facts} onDelete={() => onDelete(null)} /> : <AppTab app={id} own={facts.settings.own[id] ?? {}} facts={facts} seen={open && id === tab} onDelete={onDelete} />}
            </Page>
          ))}
        </div>
      </div>
    </div>
  );
}

/** One tab. It keeps its place while another one is on display, and shows how much of it is seen. */
function Page({ seen, item, children }: { seen: boolean; item: string | null; children: ReactNode }) {
  const scroller = useRef<HTMLDivElement>(null);
  const body = useRef<HTMLDivElement>(null);
  const [bar, setBar] = useState<{ top: number; height: number } | null>(null);
  useEffect(() => {
    const [part, inner] = [scroller.current, body.current];
    if (!part || !inner || !seen) return;
    const see = () => {
      const { scrollTop, scrollHeight, clientHeight } = part;
      const track = clientHeight - 2 * look.sizes["scroll-edge"];
      const share = track / scrollHeight;
      setBar(scrollHeight > clientHeight ? { top: look.sizes["scroll-edge"] + scrollTop * share, height: clientHeight * share } : null);
    };
    const size = new ResizeObserver(see);
    size.observe(part);
    size.observe(inner);
    part.addEventListener("scroll", see);
    return () => {
      size.disconnect();
      part.removeEventListener("scroll", see);
    };
  }, [seen]);
  useLayoutEffect(() => {
    if (item) body.current?.querySelector(`[data-item="${item}"]`)?.scrollIntoView({ block: "nearest" });
  }, [item]);
  return (
    <div className="tab-page" data-seen={seen}>
      <div ref={scroller} className="page-scroll">
        <div ref={body} className="page-body">
          {children}
        </div>
      </div>
      {bar && <span className="page-bar" style={bar} />}
    </div>
  );
}

export function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section>
      <div className="section-title">{title}</div>
      {children}
    </section>
  );
}

export function Row({ name, item, off = false, children }: { name: string; item?: string; off?: boolean; children: ReactNode }) {
  return (
    <div className="setting" data-item={item} data-off={off} inert={off}>
      <span className="setting-name">{name}</span>
      {children}
    </div>
  );
}
