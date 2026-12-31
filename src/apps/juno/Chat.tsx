import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { ViewProps } from "../../apps";
import { Icon } from "../../icons";
import { Button, Fade, Scrollbar } from "../../parts";
import { setupStep } from "../../system/bridge";
import texts from "../../texts.json";
import { Card } from "./Card";
import { choose, clear, isEmpty, type Selection, useSelecting } from "./selecting";

const { setup, select, chat } = texts;

/** A new chat with its selections and the message box. Sending follows in the next round. */
export function Chat({ shown, open, facts }: ViewProps) {
  const { list } = useSelecting();
  const [text, setText] = useState("");
  const field = useRef<HTMLTextAreaElement>(null);
  const seen = shown && open;
  const allowed = facts.recording === "allowed";
  const count = list.length;

  // Every opening begins with a new chat.
  useEffect(() => {
    if (!open) return;
    clear();
    setText("");
  }, [open]);

  useEffect(() => {
    if (seen && allowed && isEmpty()) choose("box");
  }, [seen, allowed]);

  const before = useRef(count);
  useEffect(() => {
    if (count > before.current) field.current?.focus();
    before.current = count;
  }, [count]);

  const hint = count === 0 ? chat.anything : count === 1 ? chat["this-selection"] : chat["these-selections"];
  return (
    <div className="juno">
      <div className="juno-bar">
        <button type="button" className="part icon-button" aria-label={setup.chats} disabled>
          <Icon name="chats" />
        </button>
        <span className="title juno-title juno-name">
          <Fade value={list[0]?.title ?? chat.new} wide>
            <span className="juno-name-text" data-new={!count}>
              {list[0]?.title ?? chat.new}
            </span>
          </Fade>
        </span>
        <button type="button" className="part icon-button" aria-label={chat.temporary} disabled>
          <Icon name="temporary" />
        </button>
      </div>
      {allowed ? <Cards list={list} /> : <Permission restarts={facts.recording === "restart"} />}
      <div className="message">
        <div className="message-box" onMouseDown={(event) => event.target !== field.current && (event.preventDefault(), field.current?.focus())}>
          <div className="message-line">
            {!text && (
              <span className="message-hint" aria-hidden="true">
                <Fade value={hint}>{hint}</Fade>
              </span>
            )}
            <textarea ref={field} rows={1} value={text} aria-label={hint} spellCheck={false} onChange={(event) => setText(event.target.value)} onKeyDown={(event) => event.key === "Enter" && !event.shiftKey && event.preventDefault()} />
          </div>
          <div className="message-buttons">
            <button type="button" className="part model" aria-label={`${chat.who}: ${chat.model}`} disabled>
              {chat.model}
              <Icon name="down" />
            </button>
            <button type="button" className="part send" aria-label={chat.send} disabled={!text.trim()}>
              <Icon name="send" />
            </button>
          </div>
        </div>
      </div>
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

function Cards({ list }: { list: Selection[] }) {
  const scroller = useRef<HTMLDivElement>(null);
  const inside = useRef<HTMLDivElement>(null);
  const [total, setTotal] = useState<{ top: number; share: number } | null>(null);
  const count = useRef(list.length);
  useEffect(() => {
    const [part, all] = [scroller.current, inside.current];
    if (!part || !all) return;
    const see = () => {
      const { scrollTop, scrollHeight, clientHeight } = part;
      setTotal(scrollHeight > clientHeight ? { top: scrollTop / scrollHeight, share: clientHeight / scrollHeight } : null);
    };
    const size = new ResizeObserver(see);
    size.observe(part);
    size.observe(all);
    part.addEventListener("scroll", see);
    return () => {
      size.disconnect();
      part.removeEventListener("scroll", see);
    };
  }, []);
  // A new selection stands at the end, and the end is always seen.
  useLayoutEffect(() => {
    if (list.length > count.current && scroller.current) scroller.current.scrollTop = scroller.current.scrollHeight;
    count.current = list.length;
  }, [list.length]);
  return (
    <div className="cards">
      <div ref={scroller} className="cards-scroll tiled">
        <div ref={inside} className="cards-list">
          {list.map((selection) => (
            <Card key={selection.id} selection={selection} />
          ))}
        </div>
      </div>
      {total && <Scrollbar {...total} scroller={scroller} />}
    </div>
  );
}
