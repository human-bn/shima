import { expect, test, vi } from "vitest";
import type { Facts, Local, LocalModel, Model, Offer } from "../../apps";

vi.mock("../../system/bridge", () => ({ library: () => ({ ask: vi.fn(), save: vi.fn(), load: async () => null }) }));
const { answerer, answersOf, nameOf, search } = await import("./choosing");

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

const here = (id: string, runs = true, provider: LocalModel["provider"] = "ollama"): LocalModel => ({ provider, id, name: id, efforts: false, sees: true, runs });
const facts = (source: string, near: Partial<Local>) =>
  ({
    settings: { own: { juno: { "model-source": source } } },
    models: [claude],
    nearby: { looked: true, models: [], address: null, chosen: null, web: "unknown", ...near },
  }) as unknown as Facts;

test("the source in the settings decides, so that nothing goes to a provider by accident (JR63, J17)", () => {
  const near = { models: [here("qwen"), here("gemma")], chosen: { provider: "ollama", model: "qwen" } as const };
  const old = { provider: "claude", model: "opus-5-6" } as const;
  const local = { provider: "ollama", model: "gemma" } as const;
  const name = (...from: Parameters<typeof answersOf>) => nameOf(answersOf(...from).by);
  expect(name(facts("local-model", near), old, old)).toBe("qwen");
  expect(name(facts("local-model", near), local, old)).toBe("gemma");
  expect(name(facts("api-key", near), local, old)).toBe("Opus 5.6");
  expect(name(facts("api-key", near), local, null)).toBe("Claude Auto");
  expect(name(facts("local-model", { ...near, chosen: null }), old, old)).toBe("Select model");
});

test("only the program of the model in use has to run (JR26, J18)", () => {
  const near = { models: [here("qwen", false), here("gemma-4", true, "lm-studio")], chosen: { provider: "ollama", model: "qwen" } as const };
  expect(answersOf(facts("local-model", near), null, null)).toMatchObject({ down: true, by: { is: { name: "qwen" } } });
  expect(answersOf(facts("local-model", near), { provider: "lm-studio", model: "gemma-4" }, null)).toMatchObject({ down: false });
  expect(answersOf(facts("local-model", { ...near, looked: false }), null, null)).toMatchObject({ down: false });
  expect(answersOf(facts("api-key", near), null, null)).toMatchObject({ here: false, down: false });
});
