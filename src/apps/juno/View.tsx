import "./juno.css";
import "./select.css";
import "./selector.css";
import "./talk.css";
import "./chats.css";
import type { Facts, ViewProps } from "../../apps";
import { Icon } from "../../icons";
import { Button } from "../../parts";
import { setupStep } from "../../system/bridge";
import texts from "../../texts.json";
import { Chat } from "./Chat";
import { Modes } from "./Modes";

const { setup } = texts;
const names: Record<string, string> = { allow: setup.allow, restart: setup.restart, connect: setup.connect };

/** Until a model is connected, Juno shows the steps of its setup. */
export function View(props: ViewProps) {
  return props.facts.setup.step === "done" ? <Chat {...props} /> : <Steps {...props} />;
}

/** The row above the window. */
export function Extras({ facts }: { facts: Facts }) {
  return <Modes off={facts.setup.step !== "done" || facts.recording !== "allowed"} />;
}

function Steps({ facts }: ViewProps) {
  const { steps, step } = facts.setup;
  const now = steps.indexOf(step);
  return (
    <div className="juno">
      <div className="juno-bar">
        <button type="button" className="part icon-button" aria-label={setup.chats} disabled>
          <Icon name="chats" />
        </button>
        <span className="title juno-title">{setup.title}</span>
      </div>
      <ol className="steps">
        {steps.map((id, index) => (
          <li key={id} aria-current={index === now ? "step" : false}>
            <div className="step">
              <span className="step-sign" data-done={index < now}>
                {index < now ? <Icon name="check" /> : index + 1}
              </span>
              <span className="step-name">{names[id]}</span>
            </div>
            {index === now && id === "allow" && (
              <div className="step-buttons">
                <Button look="primary" onPress={() => setupStep("allow", false)}>
                  {setup["open-settings"]}
                </Button>
                <Button look="skip" onPress={() => setupStep("allow", true)}>
                  {setup.skip}
                </Button>
              </div>
            )}
            {index === now && id === "restart" && (
              <div className="step-buttons">
                <Button look="primary" onPress={() => setupStep("restart", false)}>
                  {setup.restart}
                </Button>
              </div>
            )}
          </li>
        ))}
      </ol>
    </div>
  );
}
