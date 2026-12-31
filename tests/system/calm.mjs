import { beforeEach } from "vitest";
import { nobodyThere } from "../measure/processes.mjs";

const HALF_A_DAY = 12 * 60 * 60 * 1000;

// These tests open windows. On a computer that somebody uses, each one waits until nobody is there.
if (!process.env.CI) beforeEach(() => nobodyThere(60), HALF_A_DAY);
