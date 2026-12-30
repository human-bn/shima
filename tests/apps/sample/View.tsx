import type { ViewProps } from "../../../src/apps";

/** An app that states little and uses only the shared parts. */
export function View({ settings }: ViewProps) {
  if (settings.Size === "Broken") throw new Error("broken");
  return <span className="setting-name">{String(settings.Size)}</span>;
}
