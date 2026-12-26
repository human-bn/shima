import { readFileSync } from "node:fs";
import { join } from "node:path";
import { transformWithOxc } from "vite";
import { root } from "../checks/read.mjs";

const folder = join(root, "vendor/mathquill/src");
const order = [
  "intro.js",
  "has-spacing-bug.ts",
  "utils.ts",
  "dom.ts",
  "unicode.ts",
  "browser.ts",
  "animate.ts",
  "services/aria.ts",
  "domFragment.ts",
  "tree.ts",
  "cursor.ts",
  "controller.ts",
  "publicapi.ts",
  "services/parser.util.ts",
  "services/saneKeyboardEvents.util.ts",
  "services/exportText.ts",
  "services/focusBlur.ts",
  "services/keystroke.ts",
  "services/latex.ts",
  "services/mouse.ts",
  "services/scrollHoriz.ts",
  "services/textarea.ts",
  "commands/math.ts",
  "commands/text.ts",
  "commands/math/advancedSymbols.ts",
  "commands/math/basicSymbols.ts",
  "commands/math/commands.ts",
  "commands/math/LatexCommandInput.ts",
  "outro.js",
];
const id = "\0mathquill.ts";

export const mathquill = () => ({
  name: "mathquill",
  resolveId: (name) => (name === "mathquill" ? id : null),
  async load(name) {
    if (name !== id) return null;
    const joined = order
      .map((file) => readFileSync(join(folder, file), "utf8"))
      .join("\n")
      .replaceAll("{VERSION}", "v0.10.1");
    const { code } = await transformWithOxc(joined, "mathquill.ts", {
      target: "safari17",
      assumptions: { setPublicClassFields: true },
      typescript: { removeClassFieldsWithoutInitializer: true },
    });
    return `${code}\nexport default window.MathQuill;`;
  },
});
