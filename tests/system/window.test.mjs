import { expect, test } from "vitest";
import { start } from "./program.mjs";

test("the window opens with the keyboard and closes again (A14)", async () => {
  const program = start(process.env.TEST_PROGRAM);
  await program.next();
  const state = () => program.ask({ do: "state" });
  await expect.poll(async () => (await state()).pageReady, { timeout: 20000 }).toBe(true);
  for (let round = 0; round < 3; round++) {
    await program.ask({ do: "toggle" });
    await expect.poll(state).toMatchObject({ visible: true, keyboard: true });
    await program.ask({ do: "toggle" });
    await expect.poll(state).toMatchObject({ visible: false, keyboard: false });
  }
  await program.ask({ do: "quit" });
  await program.ended;
}, 30000);
