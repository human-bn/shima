import { type KeyboardEvent, useDeferredValue, useEffect, useMemo, useRef, useState } from "react";
import { Icon } from "../../icons";
import look from "../../look.json";
import { Folds, Scrollbar, type Total, useLayer } from "../../parts";
import { library } from "../../system/bridge";
import texts from "../../texts.json";
import { begin, type Entry, open, rename } from "./asking";

const { chats: words } = texts;
const { read } = library("juno");
const day = 24 * 60 * 60 * 1000;

/** Which days a chat stands under, as people count them. */
export function ageOf(time: number, now = new Date()) {
  const midnight = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  if (time >= midnight) return words.today;
  // A day can have 23 or 25 hours, so its middle is asked.
  const days = Math.ceil((midnight - time) / day - 1 / 24);
  if (days <= 1) return words.yesterday;
  const [week = 0, month = 0] = look.waits["chat-days"];
  if (days <= week) return words.week;
  if (days <= month) return words.month;
  return words.older;
}

type Row = { key: string; title: string } | { key: string; chat: Entry };

export function rowsOf(list: Entry[], now?: Date): Row[] {
  let before = "";
  return list.flatMap((entry): Row[] => {
    const title = ageOf(entry.time, now);
    const row = { key: String(entry.id), chat: entry };
    if (title === before) return [row];
    before = title;
    return [{ key: title, title }, row];
  });
}

interface Props {
  shown: boolean;
  /** The chat on display with its name, and a number that changes with every change of a chat. */
  change: unknown;
  onClose: () => void;
  onDelete: (id: number) => void;
}

/** The menu of the saved chats, above the chat at its left side. */
export function Chats({ shown, change, onClose, onDelete }: Props) {
  const [list, setList] = useState<Entry[]>([]);
  const [text, setText] = useState("");
  const [found, setFound] = useState<Set<number> | null>(null);
  const [renames, setRenames] = useState<number | null>(null);
  const [total, setTotal] = useState<Total | null>(null);
  const wanted = useDeferredValue(text.trim());
  const scroller = useRef<HTMLElement>(null);
  const field = useRef<HTMLInputElement>(null);
  useLayer(shown, ".chats, .prompt", () => (renames === null ? onClose() : setRenames(null)));

  useEffect(() => {
    if (!shown) return;
    let alive = true;
    void read<{ list: Entry[] }>({ do: "chats" }).then((all) => alive && all && setList(all.list));
    return () => void (alive = false);
  }, [shown, change]);
  useEffect(() => {
    if (shown) return;
    setText("");
    setFound(null);
    setRenames(null);
  }, [shown]);
  useEffect(() => {
    if (!wanted) return setFound(null);
    let alive = true;
    void read<number[]>({ do: "search-chats", text: wanted }).then((ids) => alive && setFound(new Set(ids)));
    return () => void (alive = false);
  }, [wanted]);

  const rows = useMemo(() => rowsOf(found ? list.filter(({ id }) => found.has(id)) : list), [list, found]);
  const see = () => {
    const part = scroller.current;
    if (!part) return;
    const { scrollTop, scrollHeight, clientHeight } = part;
    setTotal(scrollHeight > clientHeight ? { top: scrollTop / scrollHeight, share: clientHeight / scrollHeight } : null);
  };
  useEffect(see, [rows, shown]);

  const choose = (id: number) => {
    void open(id);
    onClose();
  };
  return (
    <>
      <div className="chats-shade" data-open={shown} aria-hidden="true" />
      <aside className="chats" data-open={shown} inert={!shown} role="dialog" aria-modal="true" aria-label={words.title}>
        <div className="chats-bar">
          <button type="button" className="part icon-button" aria-label={words.close} onClick={onClose}>
            <Icon name="chats" />
          </button>
          <span className="title chats-title">{words.title}</span>
        </div>
        <button
          type="button"
          className="part chats-new"
          onClick={() => {
            begin();
            onClose();
          }}
        >
          <Icon name="new-chat" />
          <span>{texts.chat.new}</span>
        </button>
        <label className="field chats-search">
          <Icon name="search" />
          <input
            ref={field}
            type="text"
            aria-label={words.search}
            placeholder={words.search}
            value={text}
            spellCheck={false}
            autoComplete="off"
            onChange={(event) => setText(event.target.value)}
          />
          {text && (
            <button type="button" className="part chats-clear" aria-label={words.clear} onClick={() => (setText(""), field.current?.focus())}>
              <Icon name="close" />
            </button>
          )}
        </label>
        <div className="chats-place">
          <nav ref={scroller} className="chats-list" aria-label={words.saved} onScroll={see}>
            <Folds items={rows} keyOf={({ key }) => key} moves={shown && !text}>
              {(row) =>
                "title" in row ? (
                  <div className="chats-day" role="presentation">
                    <span>{row.title}</span>
                  </div>
                ) : renames === row.chat.id ? (
                  <Rename
                    name={row.chat.name}
                    onDone={(name) => {
                      if (name) {
                        rename(row.chat.id, name);
                        setList((all) => all.map((one) => (one.id === row.chat.id ? { ...one, name } : one)));
                      }
                      setRenames(null);
                    }}
                  />
                ) : (
                  <div className="chats-row">
                    <button type="button" className="part chats-name" onClick={() => choose(row.chat.id)}>
                      <span>{row.chat.name || texts.chat.new}</span>
                    </button>
                    <button type="button" className="part message-tool chats-tool" data-label={words.rename} aria-label={words.rename} onClick={() => setRenames(row.chat.id)}>
                      <Icon name="edit" />
                    </button>
                    <button type="button" className="part message-tool chats-tool chats-delete" data-label={words.delete} aria-label={words.delete} onClick={() => onDelete(row.chat.id)}>
                      <Icon name="delete" />
                    </button>
                  </div>
                )
              }
            </Folds>
          </nav>
          {total && <Scrollbar {...total} scroller={scroller} />}
        </div>
      </aside>
    </>
  );
}

/** The name of a chat, changed in its row. Return keeps it, and Esc leaves the old one. */
function Rename({ name, onDone }: { name: string; onDone: (name: string | null) => void }) {
  const [text, setText] = useState(name);
  const field = useRef<HTMLInputElement>(null);
  useEffect(() => field.current?.select(), []);
  const press = (event: KeyboardEvent) => {
    if (event.key === "Enter" && !event.nativeEvent.isComposing) onDone(text.trim());
  };
  return (
    <label className="field chats-rename">
      <input ref={field} type="text" aria-label={words.name} value={text} spellCheck={false} autoComplete="off" onChange={(event) => setText(event.target.value)} onKeyDown={press} onBlur={() => onDone(text.trim())} />
    </label>
  );
}
