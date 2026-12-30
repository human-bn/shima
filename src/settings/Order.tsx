import { type PointerEvent, useEffect, useRef, useState } from "react";
import { appOf, nameOf } from "../apps";
import { AppIcon, Icon } from "../icons";
import look from "../look.json";
import { Fade } from "../parts";
import { changeSetting } from "../system/bridge";
import texts from "../texts.json";
import { times } from "../times";

interface Drag {
  /** The order while the row is held, and until it stands in its new place. */
  apps: string[];
  app: string;
  held: boolean;
  from: number;
  to: number;
  shift: number;
}

const height = look.sizes.setting;

/** The apps can be dragged. Their order counts for the buttons, the keys and the app that opens first. */
export function Order({ apps: known }: { apps: string[] }) {
  const [drag, setDrag] = useState<Drag | null>(null);
  const apps = drag?.apps ?? known;
  const timer = useRef(0);
  useEffect(() => () => clearTimeout(timer.current), []);
  const grab = (app: string, event: PointerEvent<HTMLButtonElement>) => {
    const handle = event.currentTarget;
    const from = apps.indexOf(app);
    const begin = event.clientY;
    let to = from;
    clearTimeout(timer.current);
    handle.setPointerCapture(event.pointerId);
    setDrag({ apps, app, held: true, from, to, shift: 0 });
    handle.onpointermove = ({ clientY }) => {
      const shift = Math.min((apps.length - 1 - from) * height, Math.max(-from * height, clientY - begin));
      to = from + Math.round(shift / height);
      setDrag({ apps, app, held: true, from, to, shift });
    };
    handle.onlostpointercapture = () => {
      handle.onpointermove = null;
      handle.onlostpointercapture = null;
      setDrag({ apps, app, held: false, from, to, shift: (to - from) * height });
      timer.current = window.setTimeout(() => setDrag(null), times.medium);
      if (to === from) return;
      const next = apps.filter((other) => other !== app);
      next.splice(to, 0, app);
      changeSetting("apps", next);
    };
  };
  return (
    <div role="list" className="order">
      {apps.map((app, index) => {
        const own = drag?.app === app;
        const up = drag !== null && !own && index > drag.from && index <= drag.to;
        const down = drag !== null && !own && index < drag.from && index >= drag.to;
        const place = own ? drag.to : up ? index - 1 : down ? index + 1 : index;
        const shift = own ? drag.shift : up ? -height : down ? height : 0;
        const icon = appOf(app)?.about.icon;
        const last = index === apps.length - 1;
        return (
          <div key={app} role="listitem" className="order-row" data-drags={drag !== null && !(own && drag.held)} data-lifted={own && drag.held} data-last={last} style={{ transform: `translateY(${shift}px)` }}>
            <span className="order-start">
              <button type="button" className="part order-handle" aria-label={`${texts.move} ${nameOf(app)}`} onPointerDown={(event) => grab(app, event)}>
                <Icon name="move" />
              </button>
              {icon && <AppIcon drawing={icon} />}
            </span>
            <span className="setting-name">{nameOf(app)}</span>
            <span className="aside small order-first" data-seen={place === 0}>
              {texts["opens-first"]}
            </span>
            <span className="order-number" aria-label={`${texts.number} ${place + 1}`}>
              <Fade value={String(place)}>{place + 1}</Fade>
            </span>
          </div>
        );
      })}
    </div>
  );
}
