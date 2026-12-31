import { type KeyboardEvent, useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore } from "react";
import type { ViewProps } from "../../apps";
import { Icon } from "../../icons";
import look from "../../look.json";
import { Button, Fade, Scrollbar, type Total } from "../../parts";
import { library, setupStep } from "../../system/bridge";
import texts from "../../texts.json";
import { forgetChat, isRunning, messages as now, repaired, send, stop, titleOf, useMessages, watch } from "./asking";
import { answerer, choose as chooseModel, useChosen } from "./choosing";
import { Selector } from "./Selector";
import { choose, clear, isEmpty, takeAll, useSelecting } from "./selecting";
import { Talk } from "./Talk";

const { setup, select, chat } = texts;
const { ask } = library("juno");
const { line, "message-most": most } = look.sizes;

const follow = (read: () => void) => {
  window.addEventListener("online", read);
  window.addEventListener("offline", read);
  return () => {
    window.removeEventListener("online", read);
    window.removeEventListener("offline", read);
  };
};
const useOnline = () => useSyncExternalStore(follow, () => navigator.onLine);

/** One chat with its selections and the message box. */
export function Chat({ shown, open, facts, settings, item, onSettings }: ViewProps) {
  const { list } = useSelecting();
  const messages = useMessages();
  const online = useOnline();
  const chosen = useChosen();
  const by = answerer(facts.models, chosen);
  const [selects, setSelects] = useState(false);
  const [text, setText] = useState("");
  const field = useRef<HTMLTextAreaElement>(null);
  const seen = shown && open;
  const allowed = facts.recording === "allowed";
  const count = list.length;
  const running = isRunning(messages);

  // Every opening begins with a new chat, except with an answer that still runs or that was chosen in the panel.
  const wanted = useRef(item);
  wanted.current = item;
  useEffect(() => {
    if (!open) return setSelects(false);
    const all = now();
    if (isRunning(all) || all.some(({ id }) => String(id) === wanted.current)) return;
    clear();
    forgetChat();
    setText("");
  }, [open]);
  useEffect(() => {
    watch(seen);
    if (seen && allowed && isEmpty() && !now().length) choose("box");
  }, [seen, allowed]);

  const before = useRef(count);
  useEffect(() => {
    if (count > before.current) field.current?.focus();
    before.current = count;
  }, [count]);

  const write = (next: string) => {
    if (next && !text && by) {
      const { provider } = by;
      void ask({ do: "connect", provider });
    }
    setText(next);
  };
  const go = () => {
    if (running || !by || !online || (!text.trim() && !count)) return;
    // From now on, another key never answers by itself in the place of this one.
    if (!chosen) {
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
  const begin = () => {
    clear();
    forgetChat();
    if (allowed) choose("box");
  };

  const asked = messages.length > 0;
  const title = titleOf(messages, list) ?? chat.new;
  const hint = count === 1 ? chat["this-selection"] : count > 1 ? chat["these-selections"] : asked ? chat["follow-up"] : chat.anything;
  return (
    <div className="juno">
      <div className="juno-bar">
        <button type="button" className="part icon-button" aria-label={setup.chats} disabled>
          <Icon name="chats" />
        </button>
        <span className="title juno-title juno-name">
          <Fade value={title} wide>
            <span className="juno-name-text" data-new={!asked && !count}>
              {title}
            </span>
          </Fade>
        </span>
        <button type="button" className="part icon-button" aria-label={asked ? chat.new : chat.temporary} disabled={!asked} onClick={begin}>
          <Icon name={asked ? "new-chat" : "temporary"} />
        </button>
      </div>
      {allowed || asked ? <Talk messages={messages} waiting={list} seen={seen} online={online} by={by} onSettings={onSettings} onSelect={() => setSelects(true)} /> : <Permission restarts={facts.recording === "restart"} />}
      <div className="message">
        <div className="message-box" data-off={!online} inert={!online} onMouseDown={(event) => event.target !== field.current && (event.preventDefault(), field.current?.focus())}>
          <Field field={field} text={text} hint={hint} onChange={write} onKeyDown={press} />
          <div className="message-buttons">
            <Selector
              offers={facts.models}
              chosen={chosen}
              effort={String(settings.effort)}
              off={!online || !facts.models.length}
              open={selects && seen}
              onOpen={select}
              onChosen={() => {
                repaired(["model"]);
                select(false);
              }}
            />
            {running ? (
              <button type="button" className="part send send-stop" aria-label={chat.stop} onClick={stop}>
                <Icon name="stop" />
              </button>
            ) : (
              <button type="button" className="part send" data-ready={Boolean(text.trim() && by)} aria-label={chat.send} disabled={!by || (!text.trim() && !count)} onClick={go}>
                <Icon name="send" />
              </button>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}

interface FieldProps {
  field: React.RefObject<HTMLTextAreaElement | null>;
  text: string;
  hint: string;
  onChange: (text: string) => void;
  onKeyDown: (event: KeyboardEvent) => void;
}

/** Grows with its text up to six lines, and then it scrolls. */
function Field({ field, text, hint, onChange, onKeyDown }: FieldProps) {
  const [height, setHeight] = useState(line);
  const [total, setTotal] = useState<Total | null>(null);
  const see = () => {
    const part = field.current;
    if (!part) return;
    const { scrollTop, scrollHeight, clientHeight } = part;
    setTotal(scrollHeight > clientHeight ? { top: scrollTop / scrollHeight, share: clientHeight / scrollHeight } : null);
  };
  useLayoutEffect(() => {
    const part = field.current;
    if (!part) return;
    part.style.height = `${line}px`;
    const needed = text ? Math.min(most, part.scrollHeight) : line;
    part.style.height = "";
    setHeight(needed);
  }, [text, field]);
  useLayoutEffect(see, [text, height]);
  return (
    <div className="message-line" style={{ height }}>
      {!text && (
        <span className="message-hint" aria-hidden="true">
          <Fade value={hint}>{hint}</Fade>
        </span>
      )}
      <textarea ref={field} value={text} aria-label={hint} spellCheck={false} onChange={(event) => onChange(event.target.value)} onKeyDown={onKeyDown} onScroll={see} />
      {total && <Scrollbar {...total} scroller={field} />}
    </div>
  );
}

function Permission({ restarts }: { restarts: boolean }) {
  return (
    <div className="permission">
      <span className="title">{restarts ? select.restart : select.allow}</span>
      <Button look="primary" onPress={() => setupStep(restarts ? "restart" : "allow", false)}>
        {restarts ? setup.restart : setup["open-settings"]}
      </Button>
    </div>
  );
}
