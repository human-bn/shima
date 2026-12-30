import { createRoot } from "react-dom/client";
import { Program } from "./Program";
import { followTrials } from "./system/bridge";

if (import.meta.env.VITE_TEST_ENTRANCE) {
  const { run } = await import("./trial");
  await import("./trial/apps");
  await followTrials(run);
}

const root = document.getElementById("root");
if (root) createRoot(root).render(<Program />);
