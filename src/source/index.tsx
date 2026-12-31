import "./source.css";
import { changeSetting } from "../system/bridge";
import texts from "../texts.json";

export { KeyForm } from "./KeyForm";
export { LocalSource } from "./LocalSource";

const { values } = texts;
const sources = ["api-key", "local-model"] as const;
export type From = (typeof sources)[number];

/** Where the answers come from: a provider with a key, or a model on this computer. */
export const sourceOf = (own: Record<string, unknown> | undefined): From => (own?.["model-source"] === "local-model" ? "local-model" : "api-key");

export function SourceChoice({ value }: { value: From }) {
  return (
    <div className="source-choice" role="radiogroup" aria-label={values["model-source"]}>
      {sources.map((source) => (
        <button key={source} type="button" className="part source-card" role="radio" aria-checked={source === value} onClick={() => source !== value && changeSetting("model-source", source, "juno")}>
          {values[source]}
        </button>
      ))}
    </div>
  );
}
