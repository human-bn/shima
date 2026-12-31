import "./juno.css";
import "./select.css";
import "./selector.css";
import "./talk.css";
import "./chats.css";
import { useEffect, useRef } from "react";
import type { Facts, ViewProps } from "../../apps";
import { setBlind } from "../../system/bridge";
import { closed, decideBy, opened, useChat } from "./asking";
import { Chat } from "./Chat";
import { answersOf, useChosen } from "./choosing";
import { Modes } from "./Modes";
import { clear } from "./selecting";
import { Steps } from "./Steps";

/** Until a model is connected, Juno shows the steps of its setup. A saved chat can still be read. */
export function View(props: ViewProps) {
  const { messages } = useChat();
  const { open, item } = props;
  const wanted = useRef(item);
  wanted.current = item;
  const was = useRef(false);
  useEffect(() => {
    if (open) {
      was.current = true;
      clear();
      void opened(wanted.current);
      return;
    }
    if (!was.current) return;
    was.current = false;
    closed();
  }, [open]);
  useEffect(() => {
    if (open && item) void opened(item);
  }, [open, item]);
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
