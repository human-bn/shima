import { type KeyboardEvent, useEffect, useRef, useState, useSyncExternalStore } from "react";
import type { ViewProps } from "../../apps";
import { Icon } from "../../icons";
import { Button, Fade, Prompt } from "../../parts";
import { library, setupStep } from "../../system/bridge";
import texts from "../../texts.json";
import { begin, chat as now, closed, edit, fork, isRunning, nameFor, opened, remove, repaired, send, stop, use, useChat, watch, write } from "./asking";
import { Chats } from "./Chats";
import { answerer, choose as chooseModel, useChosen } from "./choosing";
import { Field } from "./Field";
import { Selector } from "./Selector";
import { choose, clear, isEmpty, takeAll, useSelecting } from "./selecting";
import { Talk } from "./Talk";

const { setup, select: selecting, chat: words } = texts;
const { ask } = library("juno");

const follow = (read: () => void) => {
  window.addEventListener("online", read);
  window.addEventListener("offline", read);
  return () => {
    window.removeEventListener("online", read);
    window.removeEventListener("offline", read);
  };
};
const useOnline = () => useSyncExternalStore(follow, () => navigator.onLine);

type Asks = { what: "delete-chat" | "fork-temporary"; id: number };

/** One chat with its selections and the message box. */
export function Chat({ shown, open, facts, settings, item, onSettings }: ViewProps) {
  const { list } = useSelecting();
  const chat = useChat();
  const { messages, waiting, temporary } = chat;
  const online = useOnline();
  const last = useChosen();
  const chosen = chat.chosen ?? last;
  const by = answerer(facts.models, chosen);
  const [selects, setSelects] = useState(false);
  const [menu, setMenu] = useState(false);
  const [edits, setEdits] = useState<number | null>(null);
  const [asks, setAsks] = useState<{ open: boolean } & Asks>({ open: false, what: "delete-chat", id: 0 });
  const [text, setText] = useState(chat.draft);
  const field = useRef<HTMLTextAreaElement>(null);
  const seen = shown && open;
  const allowed = facts.recording === "allowed";
  const count = list.length;
  const running = isRunning(messages);

  const wanted = useRef(item);
  wanted.current = item;
  const was = useRef(false);
  useEffect(() => {
    if (open) {
      was.current = true;
      void opened(wanted.current).then(() => clear());
      return;
    }
    if (!was.current) return;
    was.current = false;
    closed();
    setSelects(false);
    setMenu(false);
    setEdits(null);
    setAsks((before) => ({ ...before, open: false }));
  }, [open]);
  useEffect(() => {
    if (open && item) void opened(item);
  }, [open, item]);
  // Every chat has a text of its own that was not sent.
  const { id } = chat;
  useEffect(() => {
    setText(now().id === id ? now().draft : "");
    setEdits(null);
  }, [id]);
  useEffect(() => {
    watch(seen);
    if (seen && allowed && isEmpty() && !now().messages.length) choose("box");
  }, [seen, allowed, id]);

  const before = useRef(count);
  useEffect(() => {
    if (count > before.current) field.current?.focus();
    before.current = count;
  }, [count]);

  const type = (next: string) => {
    if (next && !text && by) {
      const { provider } = by;
      void ask({ do: "connect", provider });
    }
    setText(next);
    write(next);
  };
  const go = () => {
    if (!by || !online || (!text.trim() && !count)) return;
    // From now on, another key never answers by itself in the place of this one.
    if (!last) {
      const { provider, model } = by;
      chooseModel({ provider, model });
    }
    send(text, takeAll(), by);
    setText("");
  };
  const select = (next: boolean) => {
    setSelects(next);
    if (!next) field.current?.focus();
  };
  const press = (event: KeyboardEvent) => {
    if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) return;
    event.preventDefault();
    go();
  };
  const renew = (secret: boolean) => {
    clear();
    begin(secret);
  };

  const asked = messages.length > 0;
  const [first] = list;
  const title = temporary ? "" : chat.name || (first ? nameFor({ id: 0, from: "user", text: "", pictures: [first] }) : "") || words.new;
  const hint = count === 1 ? words["this-selection"] : count > 1 ? words["these-selections"] : asked ? words["follow-up"] : words.anything;
  const [icon, label] = temporary ? (["close", words["end-temporary"]] as const) : asked ? (["new-chat", words.new] as const) : (["temporary", words.temporary] as const);
  const prompt = texts.prompts[asks.what];
  return (
    <div className="juno">
      <div className="juno-bar" data-temporary={temporary}>
        <button type="button" className="part icon-button" aria-label={setup.chats} onClick={() => setMenu(true)}>
          <Icon name="chats" />
        </button>
        <span className="title juno-title juno-name">
          <Fade value={title} wide>
            <span className="juno-name-text" data-new={!asked && !count}>
              {title}
            </span>
          </Fade>
        </span>
        <button type="button" className="part icon-button" data-label={label} aria-label={label} onClick={() => renew(!temporary && !asked)}>
          <Fade value={icon}>
            <Icon name={icon} />
          </Fade>
        </button>
      </div>
      {temporary && !asked && !count ? (
        <div className="temporary">
          <Icon name="temporary" />
          <span className="title">{words.temporary}</span>
        </div>
      ) : allowed || asked ? (
        <Talk
          key={id}
          messages={messages}
          queue={waiting}
          waiting={list}
          edits={edits}
          seen={seen}
          online={online}
          by={by}
          onSettings={onSettings}
          onSelect={() => setSelects(true)}
          onFork={(answer) => (temporary ? setAsks({ open: true, what: "fork-temporary", id: answer }) : fork(answer))}
          onEdit={setEdits}
          onSend={(question, time) => by && edit(question, time, by)}
        />
      ) : (
        <Permission restarts={facts.recording === "restart"} />
      )}
      <div className="message">
        <div className="message-box" data-off={!online} inert={!online} onMouseDown={(event) => event.target !== field.current && (event.preventDefault(), field.current?.focus())}>
          <Field field={field} text={text} hint={hint} onChange={type} onKeyDown={press} />
          <div className="message-buttons">
            <Selector
              offers={facts.models}
              chosen={chosen}
              effort={String(settings.effort)}
              off={!online || !facts.models.length}
              open={selects && seen}
              onOpen={select}
              onChosen={(choice) => {
                use(choice);
                repaired(["model"]);
                select(false);
              }}
            />
            {running && (
              <button type="button" className="part send send-stop" aria-label={words.stop} onClick={stop}>
                <Icon name="stop" />
              </button>
            )}
            {(!running || text.trim() || count > 0) && (
              <button type="button" className="part send" data-ready={Boolean(text.trim() && by)} aria-label={words.send} disabled={!by || (!text.trim() && !count)} onClick={go}>
                <Icon name="send" />
              </button>
            )}
          </div>
        </div>
      </div>
      <Chats shown={menu && seen} change={chat} onClose={() => setMenu(false)} onDelete={(own) => setAsks({ open: true, what: "delete-chat", id: own })} />
      <Prompt
        open={asks.open && seen}
        title={prompt.title}
        second={"second" in prompt ? prompt.second : undefined}
        yes={prompt.yes}
        deletes={asks.what === "delete-chat"}
        onYes={() => {
          setAsks({ ...asks, open: false });
          if (asks.what === "delete-chat") remove(asks.id);
          else fork(asks.id);
        }}
        onCancel={() => setAsks({ ...asks, open: false })}
      />
    </div>
  );
}

function Permission({ restarts }: { restarts: boolean }) {
  return (
    <div className="permission">
      <span className="title">{restarts ? selecting.restart : selecting.allow}</span>
      <Button look="primary" onPress={() => setupStep(restarts ? "restart" : "allow", false)}>
        {restarts ? setup.restart : setup["open-settings"]}
      </Button>
    </div>
  );
}
