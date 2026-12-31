import { useEffect, useRef } from "react";
import { layers } from "../layers";

/** Closes a menu with Esc, and with a press anywhere outside of its own parts, unless only Esc may do it. */
export function useLayer(open: boolean, own: string, onClose: () => void, byPress = true) {
  const close = useRef(onClose);
  close.current = onClose;
  useEffect(() => {
    if (!open) return;
    const elsewhere = (event: Event) => {
      if (!(event.target instanceof Element && event.target.closest(own))) close.current();
    };
    const take = (event: KeyboardEvent) => {
      // A prompt above the menu is asked first.
      if (event.key !== "Escape" || layers.prompt) return false;
      close.current();
      return true;
    };
    layers.capture = take;
    if (byPress) window.addEventListener("mousedown", elsewhere, true);
    return () => {
      if (layers.capture === take) layers.capture = null;
      window.removeEventListener("mousedown", elsewhere, true);
    };
  }, [open, own, byPress]);
}
