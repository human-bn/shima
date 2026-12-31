import { settled } from "./src/apps/juno/reading.ts";
for (const t of ["costs $5 ~~wrong value~~ $pK_a$ at", "costs $5 ~~wrong value~~ $pK_a$ at\n", "costs $5 ~~wrong value~~ $pK_a$ at\n3", "costs $5 and", "a $5", "x $5 y $K$ z"]) console.log(JSON.stringify(t), "→", JSON.stringify(settled(t)));
