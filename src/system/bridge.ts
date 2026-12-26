import { invoke } from "@tauri-apps/api/core";

export const pageReady = () => invoke<void>("page_ready");
