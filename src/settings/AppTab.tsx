import { useState } from "react";
import { appOf, type Facts, type History, type Provider, type Setting } from "../apps";
import { Icon } from "../icons";
import look from "../look.json";
import { Button, Picker, Segmented, Switch } from "../parts";
import { sourceOf } from "../source";
import { changeSetting, library, signIn } from "../system/bridge";
import texts from "../texts.json";
import { Row, Section } from "./Settings";
import { Source } from "./Source";

const { values } = texts;
const text = (key: string) => (values as Record<string, string>)[key] ?? key;
const choices = (list: string[]) => list.map((value) => ({ value, text: text(value) }));
const fonts: Record<string, string> = look["math-fonts"];

interface Props {
  app: string;
  own: Record<string, unknown>;
  facts: Facts;
  seen: boolean;
  onDelete: (key: Provider) => void;
}

/** Settings that belong together. The first one of them states their title. */
function groups(settings: Setting[]) {
  const all: Setting[][] = [];
  for (const setting of settings) {
    const last = all.at(-1);
    if (!last || "keys" in setting || ("on" in setting && setting.title)) all.push([setting]);
    else last.push(setting);
  }
  return all;
}

/** Draws the settings that an app states in its description. */
export function AppTab({ app, own, facts, seen, onDelete }: Props) {
  const source = sourceOf(own);
  const isHere = source === "local-model";
  const { chosen, web } = facts.nearby;
  const { provider } = chosen ?? {};
  const signs = isHere && provider === "ollama" && web === "sign-in";
  const cannotSearch = isHere && provider === "lm-studio";
  return groups(appOf(app)?.about.settings ?? []).map((group) => {
    const [first] = group;
    if (!first) return null;
    if ("keys" in first) return <Source key={first.key} source={source} facts={facts} seen={seen} onDelete={onDelete} />;
    const rows = group.map((setting) => ("keyed" in setting && isHere ? null : <One key={setting.key} app={app} setting={setting} value={own[setting.key]} signs={signs} off={cannotSearch && "on" in setting && setting.signs === true} folder={facts.folder} />));
    return "on" in first && first.title ? (
      <Section key={first.key} title={text(first.title)}>
        {rows}
      </Section>
    ) : (
      rows
    );
  });
}

function One({ app, setting, value, signs, off, folder }: { app: string; setting: Setting; value: unknown; signs: boolean; off: boolean; folder: string }) {
  const change = (next: unknown) => changeSetting(setting.key, next, app);
  const name = text(setting.key);
  if ("on" in setting) {
    return (
      <Row name={name} off={off}>
        {signs && setting.signs ? (
          <Button look="compact" onPress={signIn}>
            {texts.nearby["sign-in"]}
          </Button>
        ) : (
          <Switch text={name} on={(value ?? setting.on) as boolean} onChange={change} />
        )}
      </Row>
    );
  }
  if ("folder" in setting) {
    return (
      <Row name={name}>
        <span className="setting-folder">
          <Icon name="folder" />
          <span>{folder}</span>
          <Button look="compact" onPress={() => void library(app).ask({ do: "choose-folder" })}>
            {values.change}
          </Button>
        </span>
      </Row>
    );
  }
  if ("history" in setting) return <HistoryRow name={name} value={(value ?? setting.history) as History} onChange={change} />;
  const { first = undefined, choices: all = [] } = setting as { first?: string; choices?: string[] };
  return (
    <Row name={name}>
      {"fonts" in setting ? (
        <Picker name={name} value={value as string} options={choices(setting.fonts).map((one) => ({ ...one, font: fonts[one.value] }))} onChoose={change} />
      ) : (
        <Segmented small name={name} options={choices(all)} value={(value ?? first ?? all[0]) as string} onChoose={change} />
      )}
    </Row>
  );
}

const most = 999;

function HistoryRow({ name, value, onChange }: { name: string; value: History; onChange: (next: History) => void }) {
  return (
    <div className="history">
      <div className="history-title">{name}</div>
      <Segmented small wide name={name} options={choices(["time", "off", "never"])} value={value.when} onChoose={(when) => onChange({ ...value, when: when as History["when"] })} />
      <div className="well-holder" data-seen={value.when === "time"} inert={value.when !== "time"}>
        <div className="well-inside">
          <div className="well">
            <span className="setting-name">{texts["clear-after"]}</span>
            <Count value={value.count} onChange={(count) => onChange({ ...value, count })} />
            <Segmented small name={texts.unit} options={choices(["hours", "days", "weeks"])} value={value.unit} onChoose={(unit) => onChange({ ...value, unit: unit as History["unit"] })} />
          </div>
        </div>
      </div>
    </div>
  );
}

/** Takes whole numbers only. An empty field keeps the number that counts. */
function Count({ value, onChange }: { value: number; onChange: (value: number) => void }) {
  const [typed, setTyped] = useState<string | null>(null);
  const type = (next: string) => {
    const digits = next.replace(/\D/g, "").replace(/^0+/, "").slice(0, String(most).length);
    setTyped(digits);
    if (digits) onChange(Number(digits));
  };
  return (
    <input
      className="count"
      type="text"
      inputMode="numeric"
      aria-label={texts["number-field"]}
      value={typed ?? value}
      spellCheck={false}
      autoComplete="off"
      onFocus={(event) => event.currentTarget.select()}
      onChange={(event) => type(event.target.value)}
      onBlur={() => setTyped(null)}
    />
  );
}
