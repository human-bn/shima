import "./tray.css";
import type { Facts } from "../apps";
import { wordsOf } from "../keys";
import type { Layout } from "../state";
import texts from "../texts.json";

/** Points at the icon once, after the first start. */
export function Tip({ open, facts, plan }: { open: boolean; facts: Facts; plan: Layout }) {
  const { tips } = texts;
  const text = facts.taken ? tips["no-keys"] : facts.icon === "missing" ? tips["no-icon"] : facts.icon === "hidden" ? tips.hidden : tips.open;
  const words = wordsOf(facts.settings.shortcut, facts.sign).join(" ");
  const { x, y, width } = plan.tip;
  return (
    <span className="tip" role="status" data-open={open} style={{ top: y, right: `calc(100% - ${x + width}px)` }}>
      {facts.icon !== "missing" && <span className="tip-arrow" aria-hidden="true" />}
      {text.replace("{keys}", words)}
    </span>
  );
}
