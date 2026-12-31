import { expect, test } from "vitest";
import { guesses, providerOf, textOf } from "./providers";

test("the provider is found from the form of the key (JR60)", () => {
  for (const [key, provider] of [
    ["sk-ant-api03-abc_DEF", "claude"],
    ["sk-proj-abc", "chatgpt"],
    ["sk-svcacct-abc", "chatgpt"],
    ["sk-abc", "chatgpt"],
    [`AIza${"a".repeat(35)}`, "gemini"],
    ["AQ.Ab8", "gemini"],
    ["a1B2".repeat(8), "mistral"],
    [` ${"a1B2".repeat(8)}\n`, "mistral"],
    ["a1B2".repeat(7), null],
    ["something-else", null],
    ["s", null],
  ] as const) {
    expect([key, providerOf(key)]).toEqual([key, provider]);
  }
  expect(guesses).toEqual({ probable: ["mistral", "gemini"], others: ["claude", "chatgpt"] });
});

test("every failure has its text, and only credit names the provider (JR46)", () => {
  expect(textOf({ why: "credit" }, "chatgpt")).toBe("ChatGPT out of credit");
  expect(textOf({ why: "limited", seconds: 24 }, "claude", 24)).toBe("Requests limited, 24s left");
  expect(textOf({ why: "limited", seconds: 24 }, "claude", 0)).toBe("Requests limited");
  expect(textOf({ why: "large" }, "claude")).toBe("Selection too large, select a smaller area");
  expect(textOf({ why: "key" }, "gemini")).toBe("API key rejected");
});
