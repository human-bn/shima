import { createRoot } from "react-dom/client";
import { Page } from "./Page";
import { followTrials, pageReady } from "./system/bridge";

if (import.meta.env.VITE_TEST_ENTRANCE) {
  const { run } = await import("./trial");
  await followTrials(run);
}

const root = document.getElementById("root");
if (root) createRoot(root).render(<Page onReady={pageReady} />);
