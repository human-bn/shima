import { type CSSProperties, useLayoutEffect, useRef } from "react";
import "./tray.css";
import { appOf, type Detail, type Facts, nameOf } from "../apps";
import { AppIcon, Icon } from "../icons";
import { wordsOf } from "../keys";
import { Button, Dots, Fade } from "../parts";
import type { Layout, Target } from "../state";
import { chooseTray, drawTray } from "../system/bridge";
import texts from "../texts.json";

const signs = import.meta.env.TAURI_ENV_PLATFORM === "windows" ? texts.signs.windows : texts.signs.mac;
const open = (target: Target | null) => chooseTray({ do: "open", target });
const names = { stop: texts.stop, copy: texts.copy, folder: texts["show-in-downloads"] };

interface Props {
  name: string;
  facts: Facts;
  plan: Layout;
  tray: { open: boolean; turn: number };
  /** Whether the panel stands over the open program. It is solid then. */
  over: boolean;
}

/** The right-click panel. It tells its height before the system part shows it. */
export function Tray({ name, facts, plan, tray, over }: Props) {
  const own = useRef<HTMLDivElement>(null);
  const { settings, details, update, sign } = facts;
  useLayoutEffect(() => {
    if (!tray.open) return;
    const height = own.current?.offsetHeight ?? 0;
    requestAnimationFrame(() => drawTray(tray.turn, height));
  }, [tray.open, tray.turn, details]);
  const place: CSSProperties = plan.hangs ? { top: plan.tray.y } : { bottom: `calc(100% - ${plan.tray.y + plan.tray.height}px)` };
  const ready = update.state === "ready";
  return (
    <div ref={own} className="tray" role="menu" aria-label={name} data-open={tray.open} data-over={over} inert={!tray.open} style={{ left: plan.tray.x, ...place }}>
      <div className="tray-head">
        <span className="tray-logo">
          <Icon name="logo" />
        </span>
        <span className="tray-name">{name}</span>
        <span className="aside small">{wordsOf(settings.shortcut, sign).join(" ")}</span>
        <Button look="compact" onPress={() => open(null)}>
          {texts.open}
        </Button>
      </div>
      <Line />
      <div className="tray-apps">
        {settings.apps.map((app) => (
          <App key={app} app={app} details={details[app] ?? []} />
        ))}
      </div>
      <Line />
      <Entry text={texts["settings-more"]} onPress={() => open({ view: "settings" })}>
        <span className="aside small">{signs.settings}</span>
      </Entry>
      <Entry
        text={ready ? texts["restart-to-update"] : texts["check-updates-more"]}
        onPress={() => (ready ? chooseTray({ do: "restart" }) : open({ view: "settings", tab: "general", item: "update" }))}
      >
        <span className="tray-version">{ready ? update.version : facts.version}</span>
      </Entry>
      <Entry text={texts.quit} onPress={() => chooseTray({ do: "quit" })}>
        <span className="aside small">{signs.quit}</span>
      </Entry>
    </div>
  );
}

const Line = () => <div className="tray-line" aria-hidden="true" />;

function Entry({ text, onPress, children }: { text: string; onPress: () => void; children: React.ReactNode }) {
  return (
    <button type="button" className="part tray-entry" role="menuitem" onClick={onPress}>
      <span className="tray-text">{text}</span>
      {children}
    </button>
  );
}

function App({ app, details }: { app: string; details: Detail[] }) {
  const icon = appOf(app)?.about.icon;
  const value = details.find((detail) => detail.kind === "value");
  const rows = details.filter((detail) => detail.kind !== "value");
  return (
    <div role="group" aria-label={nameOf(app)}>
      <div className="tray-line-of">
        <button type="button" className="part tray-app" role="menuitem" onClick={() => open({ view: app })}>
          {icon && <AppIcon drawing={icon} />}
          <span className="tray-text">{nameOf(app)}</span>
        </button>
        {value && (
          <>
            <button type="button" className="part tray-value" role="menuitem" onClick={() => open({ view: app, item: value.id })}>
              <span className="tray-text">
                {value.name && <i>{value.name}</i>}
                {value.name ? ` = ${value.value}` : value.value}
              </span>
            </button>
            <Press app={app} detail={value} />
          </>
        )}
      </div>
      {rows.map((detail) => (
        <One key={detail.id} app={app} detail={detail} />
      ))}
    </div>
  );
}

function Press({ app, detail }: { app: string; detail: Detail }) {
  if (!detail.button) return null;
  return (
    <button type="button" className="part tray-press" aria-label={names[detail.button]} onClick={() => chooseTray({ do: "press", app, detail: detail.id })}>
      <Icon name={detail.button} />
    </button>
  );
}

function One({ app, detail }: { app: string; detail: Detail }) {
  const { kind, name, value, percent = 0 } = detail;
  return (
    <div className="tray-detail" data-kind={kind}>
      <div className="tray-line-of" data-press={detail.button !== undefined}>
        <button type="button" className="part tray-row" role="menuitem" onClick={() => open({ view: app, item: detail.id })}>
          {kind === "done" && <Icon name="check" />}
          {kind === "failed" && <Icon name="warning" />}
          <span className="tray-text">{name}</span>
          {kind === "working" && <Dots name={texts.working} />}
          {kind === "progress" ? <span className="aside small digits">{percent}%</span> : value && <span className="aside small digits"><Fade value={value}>{value}</Fade></span>}
        </button>
        <Press app={app} detail={detail} />
      </div>
      {kind === "progress" && (
        <div className="tray-bar" role="progressbar" aria-label={name} aria-valuenow={percent}>
          <span style={{ width: `${percent}%` }} />
        </div>
      )}
    </div>
  );
}
