import { createRoot } from "react-dom/client";
import { Page } from "./Page";
import { pageReady } from "./system/bridge";

const root = document.getElementById("root");
if (root) createRoot(root).render(<Page onReady={pageReady} />);
