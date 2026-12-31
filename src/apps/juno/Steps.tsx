import { type ReactNode, useEffect, useState } from "react";
import type { ViewProps } from "../../apps";
import { Icon } from "../../icons";
import { Button, Folds, Prompt } from "../../parts";
import { KeyForm, LocalSource, SourceChoice, sourceOf } from "../../source";
import { lookLocal, setupStep, signIn } from "../../system/bridge";
import texts from "../../texts.json";
import { remove } from "./asking";
import { Chats } from "./Chats";
import { isSame } from "./choosing";

const { setup, nearby: words, prompts } = texts;
const names: Record<string, string> = { allow: setup.allow, restart: setup.restart, connect: setup.connect, sign: setup.sign };

/** What stands under a step: its own part, or nothing. */
const own: Record<string, string[]> = Object.fromEntries(Object.keys(names).map((id) => [id, [id]]));
const none: string[] = [];

/** The setup of Juno: the permission of macOS, a model, and the web search of Ollama. */
export function Steps({ facts, shown, open }: ViewProps) {
  const { steps, step } = facts.setup;
  const now = steps.indexOf(step);
  const seen = shown && open;
  const source = sourceOf(facts.settings.own.juno);
  const [menu, setMenu] = useState(false);
  const [deletes, setDeletes] = useState<number | null>(null);
  const { chosen, models } = facts.nearby;
  const connected = chosen && models.find(({ provider, id }) => isSame(chosen, { provider, model: id }));

  // The user may have signed in while the program was closed.
  useEffect(() => {
    if (seen && step === "sign") void lookLocal(null, true);
  }, [seen, step]);

  const skip = (id: string) => (
    <Button look="skip" onPress={() => setupStep(id, true)}>
      {setup.skip}
    </Button>
  );
  const bodies: Record<string, ReactNode> = {
    allow: (
      <div className="step-buttons">
        <Button look="primary" onPress={() => setupStep("allow", false)}>
          {setup["open-settings"]}
        </Button>
        {skip("allow")}
      </div>
    ),
    restart: (
      <div className="step-buttons">
        <Button look="primary" onPress={() => setupStep("restart", false)}>
          {setup.restart}
        </Button>
      </div>
    ),
    connect: (
      <div className="step-source">
        <SourceChoice value={source} />
        <div className="key-well">{source === "local-model" ? <LocalSource local={facts.nearby} seen={seen && step === "connect"} setup /> : <KeyForm key={String(seen)} />}</div>
      </div>
    ),
    sign: (
      <div className="step-buttons">
        <Button look="primary" onPress={signIn}>
          {words["sign-in"]}
        </Button>
        {skip("sign")}
      </div>
    ),
  };
  return (
    <div className="juno">
      <div className="juno-bar">
        <button type="button" className="part icon-button" aria-label={setup.chats} onClick={() => setMenu(true)}>
          <Icon name="chats" />
        </button>
        <span className="title juno-title">{setup.title}</span>
      </div>
      <ol className="steps">
        {steps.map((id, index) => (
          <li key={id} aria-current={index === now ? "step" : false}>
            <div className="step">
              <span className="step-signs">
                <span className="step-sign" data-seen={index >= now} aria-hidden={index < now}>
                  {index + 1}
                </span>
                <span className="step-sign" data-done data-seen={index < now} aria-hidden={index >= now}>
                  <Icon name="check" />
                </span>
              </span>
              <span className="step-name">{names[id]}</span>
              {id === "connect" && index < now && connected && <span className="step-model">{connected.name}</span>}
            </div>
            <Folds items={index === now ? (own[id] ?? none) : none} keyOf={String} moves={seen}>
              {(one) => <div className="step-body">{bodies[one]}</div>}
            </Folds>
          </li>
        ))}
      </ol>
      <Chats shown={menu && seen} change={deletes} onClose={() => setMenu(false)} onDelete={setDeletes} />
      <Prompt
        open={deletes !== null && seen}
        title={prompts["delete-chat"].title}
        yes={prompts["delete-chat"].yes}
        deletes
        onYes={() => {
          if (deletes !== null) remove(deletes);
          setDeletes(null);
        }}
        onCancel={() => setDeletes(null)}
      />
    </div>
  );
}
