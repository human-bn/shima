import { useEffect, useRef, useState } from "react";
import type { Facts, Keys } from "../apps";
import { wordsOf } from "../keys";
import { layers } from "../layers";
import look from "../look.json";
import { Fade } from "../parts";
import { chooseKeys, waitForKeys } from "../system/bridge";
import texts from "../texts.json";

const alone = ["Alt", "Shift", "Meta", "Control", "CapsLock", "Dead", "Unidentified"];

/** A click waits for new keys. If another program has them, they stay red for a moment, and the old ones return. */
export function KeysField({ facts }: { facts: Facts }) {
  const [waits, setWaits] = useState(false);
  const [refused, setRefused] = useState<{ keys: Keys; sign: string | null } | null>(null);
  const timer = useRef(0);
  const { shortcut } = facts.settings;

  useEffect(() => {
    if (!waits) return;
    waitForKeys(true);
    let chosen = false;
    const take = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setWaits(false);
        return false;
      }
      if (alone.includes(event.key)) return true;
      const keys = { alt: event.altKey, shift: event.shiftKey, control: event.ctrlKey, command: event.metaKey, key: event.code };
      if (!(keys.alt || keys.control || keys.command)) return true;
      chosen = true;
      setWaits(false);
      const sign = event.key.length === 1 && !event.altKey ? event.key.toUpperCase() : null;
      chooseKeys(keys).then((works) => {
        if (works) return;
        setRefused({ keys, sign });
        timer.current = window.setTimeout(() => setRefused(null), look.waits["already-used"]);
      });
      return true;
    };
    const elsewhere = (event: MouseEvent) => {
      if (!(event.target instanceof Element && event.target.closest(".keys-field"))) setWaits(false);
    };
    const leave = () => setWaits(false);
    layers.capture = take;
    window.addEventListener("mousedown", elsewhere, true);
    window.addEventListener("blur", leave);
    return () => {
      layers.capture = null;
      window.removeEventListener("mousedown", elsewhere, true);
      window.removeEventListener("blur", leave);
      if (!chosen) waitForKeys(false);
    };
  }, [waits]);
  useEffect(() => () => clearTimeout(timer.current), []);

  const red = refused !== null || facts.taken;
  const words = refused ? wordsOf(refused.keys, refused.sign) : wordsOf(shortcut, facts.sign);
  const press = () => {
    clearTimeout(timer.current);
    setRefused(null);
    setWaits(true);
  };
  return (
    <Fade value={waits ? "waits" : `${red} ${words.join(" ")}`}>
      <span className="keys-field">
        {red && !waits && <span className="red small">{texts["already-used"]}</span>}
        <button
          type="button"
          className="part keys-button"
          data-waits={waits}
          data-red={red}
          aria-label={waits ? texts["press-keys"] : red ? `${words.join(" ")}, ${texts["already-used"].toLowerCase()}` : texts["change-keys"]}
          onClick={press}
        >
          {waits
            ? texts["press-keys"]
            : words.map((word) => (
                <span key={word} className="key-word">
                  {word}
                </span>
              ))}
        </button>
      </span>
    </Fade>
  );
}
