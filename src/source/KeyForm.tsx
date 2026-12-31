import { type FormEvent, useEffect, useRef, useState } from "react";
import type { Provider } from "../apps";
import { Icon } from "../icons";
import { Button, Dots, Segmented, useLayer, useLeft } from "../parts";
import { arrived, type Failure, guesses, nameOfProvider, providerOf, textOf } from "../providers";
import { submitKey } from "../system/bridge";
import texts from "../texts.json";

const words = texts["api-keys"];

/** Takes one key, asks for its provider if its form does not tell it, and has it checked once. */
export function KeyForm() {
  const [text, setText] = useState("");
  const [shown, setShown] = useState(false);
  const [asks, setAsks] = useState(false);
  const [picked, setPicked] = useState<Provider | null>(null);
  const [checks, setChecks] = useState(false);
  const [failure, setFailure] = useState<Failure | null>(null);
  const field = useRef<HTMLInputElement>(null);
  const alive = useRef(true);
  useEffect(() => {
    alive.current = true;
    return () => void (alive.current = false);
  }, []);
  const left = useLeft(failure?.until);
  const own = providerOf(text);
  const provider = own ?? picked;
  const off = checks || left > 0 || failure?.why === "key" || (asks && !provider);

  const type = (next: string) => {
    setText(next);
    setFailure(null);
    setPicked(null);
    setAsks(false);
  };
  const check = async (by: Provider) => {
    field.current?.blur();
    setFailure(null);
    setChecks(true);
    const wrong = await submitKey<Provider, Failure>(by, text.trim()).catch((): Failure => ({ why: "failed" }));
    if (!alive.current) return;
    setChecks(false);
    if (!wrong) {
      type("");
      setShown(false);
      return;
    }
    setFailure(arrived(wrong));
    if (wrong.why !== "key") field.current?.focus();
  };
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (off || !text.trim()) return;
    if (provider) void check(provider);
    else setAsks(true);
  };
  const pick = (by: Provider) => {
    if (checks) return;
    setPicked(by);
    void check(by);
  };

  return (
    <form className="key-form" onSubmit={submit}>
      <div className="key-line">
        <label className="field key-field" data-typed={Boolean(text)}>
          <input
            ref={field}
            type={shown ? "text" : "password"}
            aria-label={words.name}
            aria-invalid={failure?.why === "key"}
            placeholder={words.empty}
            value={text}
            readOnly={checks}
            spellCheck={false}
            autoComplete="off"
            onChange={(event) => type(event.target.value)}
          />
          {checks ? <Dots name={words.checks} /> : own && <span className="key-provider">{nameOfProvider(own)}</span>}
          {text && (
            <button type="button" className="part key-show" aria-label={words.show} aria-pressed={shown} onMouseDown={(event) => event.preventDefault()} onClick={() => setShown(!shown)}>
              <Icon name="eye" />
            </button>
          )}
        </label>
        {text && (
          <span className="key-submit">
            <Button look="secondary" off={off} submits>
              {words.submit}
            </Button>
          </span>
        )}
      </div>
      {asks && !own && <Guess picked={provider} onPick={pick} />}
      {failure && (
        <div className="key-note" data-wrong role="alert">
          {textOf(failure, provider ?? "claude", left)}
        </div>
      )}
      <div className="key-note">{words.stored}</div>
    </form>
  );
}

const other = "other";

function Guess({ picked, onPick }: { picked: Provider | null; onPick: (provider: Provider) => void }) {
  const [open, setOpen] = useState(false);
  useLayer(open, ".key-guess-place", () => setOpen(false));
  const hidden = picked && guesses.others.includes(picked) ? picked : null;
  const options = [...guesses.probable.map((value) => ({ value: value as string, text: nameOfProvider(value) })), { value: other, text: hidden ? nameOfProvider(hidden) : words.other }];
  return (
    <div className="key-guess">
      <span className="setting-name">{words.whose}</span>
      <div className="key-guess-place">
        <Segmented
          small
          name={words.whose}
          options={options}
          value={open || hidden ? other : picked}
          onChoose={(value) => (value === other ? setOpen(!open) : (setOpen(false), onPick(value as Provider)))}
        />
        <div className="menu key-menu" role="listbox" aria-label={words["every-other"]} data-open={open} inert={!open}>
          {guesses.others.map((provider) => (
            <button
              key={provider}
              type="button"
              className="part item"
              role="option"
              aria-selected={provider === picked}
              onClick={() => {
                setOpen(false);
                onPick(provider);
              }}
            >
              <span className="text">{nameOfProvider(provider)}</span>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
