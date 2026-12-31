import "./juno.css";
import "./select.css";
import "./selector.css";
import "./talk.css";
import "./chats.css";
import { useEffect } from "react";
import type { Facts, ViewProps } from "../../apps";
import { setBlind } from "../../system/bridge";
import { decideBy, useChat } from "./asking";
import { Chat } from "./Chat";
import { answersOf, useChosen } from "./choosing";
import { Modes } from "./Modes";
import { Steps } from "./Steps";

/** Until a model is connected, Juno shows the steps of its setup. A saved chat can still be read. */
export function View(props: ViewProps) {
  const { messages } = useChat();
  return props.facts.setup.step === "done" || messages.length ? <Chat {...props} /> : <Steps {...props} />;
}

/** The row above the window. */
export function Extras({ facts }: { facts: Facts }) {
  const { chosen } = useChat();
  const last = useChosen();
  const { by } = answersOf(facts, chosen, last);
  const isDone = facts.setup.step === "done";
  const isBlind = isDone && by?.is.sees === false;
  useEffect(() => setBlind(isBlind), [isBlind]);
  useEffect(() => decideBy((chat) => answersOf(facts, chat.chosen, last).by), [facts, last]);
  return <Modes off={!isDone || isBlind || facts.recording !== "allowed"} />;
}
