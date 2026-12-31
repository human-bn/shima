import { expect, test, vi } from "vitest";
import type { Model, Offer } from "../../apps";

vi.mock("../../system/bridge", () => ({ library: () => ({ ask: vi.fn(), save: vi.fn(), load: async () => null }) }));
const { answerer, nameOf, search } = await import("./choosing");

const model = (name: string): Model => ({ id: name.toLowerCase().replace(/[ .]/g, "-"), name, efforts: true, sees: true });
const claude: Offer = {
  provider: "claude",
  end: "8f3a",
  rejected: false,
  auto: model("Sonnet 5.6"),
  suggested: ["Opus 5.6", "Sonnet 5.6", "Haiku 5.5"].map(model),
  others: ["Sonnet 5.5", "Opus 5", "Sonnet 5"].map(model),
};
const chatgpt: Offer = { ...claude, provider: "chatgpt", auto: model("GPT-6.2 Sol"), suggested: ["GPT-6.3 Astra", "GPT-6.2 Sol"].map(model), others: [] };

test("the first key answers until the user chooses, and a gone key or model asks for a choice (J12, J25, J19)", () => {
  const name = (...from: Parameters<typeof answerer>) => nameOf(answerer(...from));
  expect(name([claude, chatgpt], null)).toBe("Claude Auto");
  expect(name([claude, chatgpt], { provider: "chatgpt", model: null })).toBe("ChatGPT Auto");
  expect(name([claude], { provider: "claude", model: "haiku-5-5" })).toBe("Haiku 5.5");
  expect(name([claude], { provider: "claude", model: "haiku-4" })).toBe("Select model");
  expect(name([claude], { provider: "chatgpt", model: null })).toBe("Select model");
  expect(name([{ ...claude, auto: null }], null)).toBe("Select model");
  expect(name([], null)).toBe("Select model");
  expect(answerer([claude], null)?.is.id).toBe("sonnet-5-6");
});

test("the search goes through all providers (JR57)", () => {
  expect(search([claude, chatgpt], " So").map(({ model, provider }) => [model.name, provider])).toEqual([
    ["Sonnet 5.6", "claude"],
    ["Sonnet 5.5", "claude"],
    ["Sonnet 5", "claude"],
    ["GPT-6.2 Sol", "chatgpt"],
  ]);
  expect(search([claude], "nothing")).toEqual([]);
});
