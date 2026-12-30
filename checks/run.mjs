import { age } from "./age.mjs";
import { features } from "./features.mjs";
import { licenses } from "./licenses.mjs";
import { look } from "./look.mjs";
import { names } from "./names.mjs";
import { places } from "./places.mjs";
import { requirements } from "./requirements.mjs";
import { texts } from "./texts.mjs";
import { versions } from "./versions.mjs";

const checks = { age, features, licenses, look, names, places, requirements, texts, versions };
await Promise.all(
  Object.entries(checks).map(async ([name, check]) => {
    const problems = await check();
    console.log(problems.length ? `${name}: FAILED\n  ${problems.join("\n  ")}` : `${name}: passed`);
    if (problems.length) process.exitCode = 1;
  }),
);
