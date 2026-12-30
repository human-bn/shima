import type { CSSProperties } from "react";
import type { Facts, Settings, Update } from "../apps";
import look from "../look.json";
import { Button, Dots, Fade, Picker, Segmented, Switch } from "../parts";
import { changeSetting, checkUpdates, restartToUpdate } from "../system/bridge";
import texts from "../texts.json";
import { KeysField } from "./KeysField";
import { Order } from "./Order";
import { Row, Section } from "./Settings";
import { SpeedSlider } from "./SpeedSlider";

const { values } = texts;
const accents = Object.entries(look.accents) as [Settings["accent"], string][];
const choices = <Value extends keyof typeof values>(list: readonly Value[]) => list.map((value) => ({ value, text: values[value] }));

export function General({ facts, onDelete }: { facts: Facts; onDelete: () => void }) {
  const { settings } = facts;
  return (
    <>
      <Section title={texts.appearance}>
        <Row name={texts.theme}>
          <Segmented small name={texts.theme} options={choices(["system", "light", "dark"])} value={settings.theme} onChoose={(theme) => changeSetting("theme", theme)} />
        </Row>
        {facts.glass && (
          <Row name={texts.background}>
            <Segmented small name={texts.background} options={choices(["glass", "solid"])} value={settings.background} onChoose={(ground) => changeSetting("background", ground)} />
          </Row>
        )}
        <Row name={texts.accent}>
          <div className="accents" role="radiogroup" aria-label={texts.accent}>
            {accents.map(([name, color]) => (
              <button
                key={name}
                type="button"
                className="part accent"
                role="radio"
                aria-label={values[name]}
                aria-checked={settings.accent === name}
                style={{ "--own": color } as CSSProperties}
                onClick={() => changeSetting("accent", name)}
              />
            ))}
          </div>
        </Row>
        <Row name={texts.speed}>
          <SpeedSlider value={settings.speed} />
        </Row>
        <Row name={texts.font}>
          <Picker
            name={texts.font}
            value={settings.font}
            options={Object.entries(look.fonts).map(([value, font]) => ({ value, text: values[value as keyof typeof values], font }))}
            onChoose={(font) => changeSetting("font", font)}
          />
        </Row>
      </Section>
      <Section title={texts["apps-title"]}>
        <Order apps={settings.apps} />
      </Section>
      <Section title={texts["system-title"]}>
        <Row name={texts.shortcut}>
          <KeysField facts={facts} />
        </Row>
        <Row name={texts.login}>
          <Switch text={texts.login} on={settings.login} onChange={(on) => changeSetting("login", on)} />
        </Row>
        <UpdateRow version={facts.version} update={facts.update} />
        <Row name={texts.stored}>
          <Button look="danger" onPress={onDelete}>
            {texts["delete-all"]}
          </Button>
        </Row>
      </Section>
    </>
  );
}

function UpdateRow({ version, update }: { version: string; update: Update }) {
  const ready = update.state === "ready";
  const name = ready ? `${texts.version} ${update.version} ${texts["is-ready"]}` : `${texts.version} ${version}`;
  const failed = update.state === "offline" || update.state === "failed";
  return (
    <Row name={name} item="update">
      <Fade value={update.state}>
        {update.state === "unknown" && (
          <Button look="compact" onPress={checkUpdates}>
            {texts["check-updates"]}
          </Button>
        )}
        {update.state === "checking" && <Dots name={texts.checking} />}
        {update.state === "current" && <span className="aside">{texts["up-to-date"]}</span>}
        {update.state === "downloading" && <span className="aside digits">{`${texts.downloading} ${update.percent}%`}</span>}
        {failed && (
          <span className="failure">
            <span className="red">{update.state === "offline" ? texts["connection-lost"] : texts["update-failed"]}</span>
            <Button look="compact" onPress={checkUpdates}>
              {texts.retry}
            </Button>
          </span>
        )}
        {ready && (
          <Button look="main" onPress={restartToUpdate}>
            {texts.restart}
          </Button>
        )}
      </Fade>
    </Row>
  );
}
