import { type FormEvent, useEffect, useRef, useState } from "react";
import type { Local, LocalModel } from "../apps";
import { Icon } from "../icons";
import { Button } from "../parts";
import { nameOfProvider } from "../providers";
import { chooseLocal, lookLocal } from "../system/bridge";
import texts from "../texts.json";

const { nearby: words, failures, chat } = texts;

interface Props {
  local: Local;
  /** Whether the user can see this. Nobody looks for a model without a reason. */
  seen: boolean;
  /** In the setup, nothing counts before the user presses Connect. */
  setup?: boolean;
}

const keyOf = ({ provider, id }: Pick<LocalModel, "provider" | "id">) => `${provider} ${id}`;
const chosenOf = ({ provider, id }: LocalModel) => ({ provider, model: id });

const programOf = ({ provider, sees }: LocalModel) => (sees ? nameOfProvider(provider) : `${nameOfProvider(provider)} · ${words["text-only"]}`);

/** The models that were found on this computer, and the address of another one. */
export function LocalSource({ local, seen, setup = false }: Props) {
  const { looked, models, chosen } = local;
  const [types, setTypes] = useState(false);
  const [picked, setPicked] = useState<string | null>(null);
  const running = models.filter(({ runs }) => runs);
  const own = chosen && keyOf({ ...chosen, id: chosen.model });
  const [first] = running;
  const now = running.find((one) => keyOf(one) === (picked ?? own)) ?? (picked || !own ? first : undefined);

  useEffect(() => {
    if (seen) void lookLocal(null, true);
    else setTypes(false);
  }, [seen]);
  // Without a choice of the user, the first model answers, as with the keys.
  const alone = !setup && seen && !chosen && first ? keyOf(first) : null;
  useEffect(() => {
    if (alone && first) void chooseLocal(chosenOf(first));
  }, [alone]);

  if (!looked) return null;
  if (!running.length)
    return (
      <div className="local-none">
        <div className="local-none-line">
          <span className="setting-name">{words.none}</span>
          <Button look="compact" onPress={() => void lookLocal(null, true)}>
            {chat.retry}
          </Button>
        </div>
        <Address address={local.address} titled />
      </div>
    );
  const pick = (model: LocalModel) => {
    setPicked(keyOf(model));
    if (!setup) void chooseLocal(chosenOf(model));
  };
  return (
    <>
      <div className="local-list" role="listbox" aria-label={words.found}>
        {running.map((model) => (
          <button key={keyOf(model)} type="button" className="part local-row" role="option" aria-selected={model === now} onClick={() => pick(model)}>
            <span className="setting-name">{model.name}</span>
            <span className="setting-name local-program">{programOf(model)}</span>
            <span className="local-sign">{model === now && <Icon name="check" />}</span>
          </button>
        ))}
      </div>
      {types ? (
        <Address address={local.address} titled={setup} onDone={() => setTypes(false)} />
      ) : setup ? (
        <div className="local-buttons">
          <Button look="primary" onPress={() => now && void chooseLocal(chosenOf(now), true)}>
            {words.connect}
          </Button>
          <Button look="skip" onPress={() => setTypes(true)}>
            {words.other}
          </Button>
        </div>
      ) : (
        <div className="local-other">
          <span className="setting-name">{words.other}</span>
          <button type="button" className="part local-open" aria-label={words.type} onClick={() => setTypes(true)}>
            <Icon name="right" />
          </button>
        </div>
      )}
    </>
  );
}

/** The address of another computer in the own network. It counts as soon as a program answers there. */
function Address({ address, titled, onDone }: { address: string | null; titled: boolean; onDone?: () => void }) {
  const [text, setText] = useState(address ?? "");
  const [checks, setChecks] = useState(false);
  const [wrong, setWrong] = useState<"down" | "forbidden" | null>(null);
  const field = useRef<HTMLInputElement>(null);
  useEffect(() => field.current?.focus(), []);
  const connect = async (event: FormEvent) => {
    event.preventDefault();
    if (checks || !text.trim()) return;
    setWrong(null);
    setChecks(true);
    const found = await lookLocal(text, true).catch(() => "down" as const);
    setChecks(false);
    if (found === "runs") onDone?.();
    else {
      setWrong(found);
      field.current?.focus();
    }
  };
  return (
    <form className={titled ? "local-address" : "local-form"} onSubmit={connect}>
      {titled && <span className="setting-name local-address-title">{words.address}</span>}
      <div className="key-line">
        <label className="field key-field">
          <input
            ref={field}
            type="text"
            aria-label={words.address}
            aria-invalid={wrong !== null}
            value={text}
            readOnly={checks}
            spellCheck={false}
            autoComplete="off"
            onChange={(event) => {
              setText(event.target.value);
              setWrong(null);
            }}
          />
        </label>
        {text.trim() && (
          <span className="key-submit">
            <Button look="secondary" off={checks} submits>
              {words.connect}
            </Button>
          </span>
        )}
      </div>
      {wrong && (
        <div className="key-note" data-wrong role="alert">
          {failures[wrong]}
        </div>
      )}
    </form>
  );
}
