import { useEffect } from "react";

export function Page({ onReady }: { onReady: () => void }) {
  useEffect(onReady, [onReady]);
  return null;
}
