import { useEffect, useRef } from "react";
import { layers } from "../layers";

/** Closes a menu with Esc, and with a press anywhere outside of its own parts. */
export function useLayer(open: boolean, own: string, onClose: () => void) {
  const close = useRef(onClose);
  close.current = onClose;
  useEffect(() => {
    if (!open) return;
    const elsewhere = (event: Event) => {
      if (!(event.target instanceof Element && event.target.closest(own))) close.current();
    };
    const take = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return false;
      close.current();
      return true;
    };
    layers.capture = take;
    window.addEventListener("mousedown", elsewhere, true);
    return () => {
      if (layers.capture === take) layers.capture = null;
      window.removeEventListener("mousedown", elsewhere, true);
    };
  }, [open, own]);
}
