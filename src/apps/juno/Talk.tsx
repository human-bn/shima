import { type KeyboardEvent, type ReactNode, useEffect, useLayoutEffect, useRef, useState } from "react";
import { Icon, type IconName } from "../../icons";
import { Button, Dots, Scrollbar, type Total, useLayer, useLeft } from "../../parts";
import { library } from "../../system/bridge";
import look from "../../look.json";
import texts from "../../texts.json";
import { times } from "../../times";
import { credit, textOf } from "../../providers";
import { type Answer, type Message, type Question, repaired, retry, sendNow, type Source, unqueue } from "./asking";
import { Blocks, canDrawFormulas, loadFormulas } from "./Blocks";
import { Card } from "./Card";
import type { Chosen } from "./choosing";
import { CopyButton } from "./CopyButton";
import { Field } from "./Field";
import { Suggestions } from "./Suggestions";
import { Pace } from "./pace";
import { Reading } from "./reading";
import type { Selection } from "./selecting";

const { chat } = texts;
const { openLink } = library("juno");

/** How near the end counts as the end. */
const NEAR = 8;

/** What a message can do besides showing its text. */
interface Ways {
  online: boolean;
  /** Who answers a new try, or nobody until the user chooses a model. */
  by: Chosen | null;
  onSettings: () => void;
  onSelect: () => void;
  onFork: (id: number) => void;
  onEdit: (id: number | null) => void;
  /** Changes a question and asks it again. */
  onSend: (id: number, text: string) => void;
}

/** A line at the end of the chat that says why nobody can be asked now, with the button that helps. */
export interface Notice {
  text: string;
  button: string;
  press: () => void;
}

interface Props extends Ways {
  notice: Notice | null;
  messages: Message[];
  /** Questions that wait for the running answer. */
  queue: Question[];
  waiting: Selection[];
  /** The question that the user changes now. */
  edits: number | null;
  seen: boolean;
  children?: ReactNode;
}

/** The messages of a chat, and below them the selections that wait. */
export function Talk({ messages, queue, waiting, edits, seen, notice, children, ...ways }: Props) {
  const talk = useRef<HTMLDivElement>(null);
  const scroller = useRef<HTMLDivElement>(null);
  const { list, show } = useSources(talk);
  const inside = useRef<HTMLDivElement>(null);
  const follows = useRef(true);
  const [total, setTotal] = useState<Total | null>(null);
  const [away, setAway] = useState(false);

  const toEnd = () => {
    const part = scroller.current;
    if (part) part.scrollTop = part.scrollHeight;
  };
  /** The way back is short, so that the eye can follow it. */
  const glide = () => {
    const part = scroller.current;
    if (!part) return;
    const from = part.scrollTop;
    const begin = performance.now();
    const step = (now: number) => {
      const share = times.large ? Math.min(1, (now - begin) / times.large) : 1;
      const to = part.scrollHeight - part.clientHeight;
      part.scrollTop = from + (to - from) * (1 - (1 - share) ** 3);
      if (share < 1) requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  };
  useEffect(() => {
    const [part, all] = [scroller.current, inside.current];
    if (!part || !all) return;
    const see = () => {
      const { scrollTop, scrollHeight, clientHeight } = part;
      setTotal(scrollHeight > clientHeight ? { top: scrollTop / scrollHeight, share: clientHeight / scrollHeight } : null);
    };
    let last = part.scrollTop;
    const scrolled = () => {
      const { scrollTop } = part;
      // The chat grows faster than its own scrolling is told. Only a way upwards comes from the user.
      if (part.scrollHeight - scrollTop - part.clientHeight < NEAR) follows.current = true;
      else if (scrollTop < last) follows.current = false;
      last = scrollTop;
      setAway(!follows.current);
      see();
    };
    const size = new ResizeObserver(() => {
      if (follows.current) toEnd();
      see();
    });
    size.observe(part);
    size.observe(all);
    part.addEventListener("scroll", scrolled);
    return () => {
      size.disconnect();
      part.removeEventListener("scroll", scrolled);
    };
  }, []);

  // A new question and a new selection always stand at the end of what is seen.
  const count = messages.length + queue.length + waiting.length + Number(notice !== null);
  const before = useRef(count);
  useLayoutEffect(() => {
    if (count > before.current) {
      follows.current = true;
      setAway(false);
      toEnd();
    }
    before.current = count;
  }, [count]);

  return (
    <div ref={talk} className="talk">
      <div ref={scroller} className="talk-scroll tiled">
        <div ref={inside} className="talk-list" data-edits={edits !== null}>
          {messages.map((one) => (one.from === "user" ? <Asked key={one.id} question={one} edits={edits === one.id} ways={ways} /> : <Answered key={one.id} answer={one} seen={seen} ways={ways} onSources={show} />))}
          {queue.map((question) => (
            <Waiting key={question.id} question={question} by={ways.by} />
          ))}
          {waiting.map((selection) => (
            <Card key={selection.id} selection={selection} />
          ))}
          {notice && (
            <div className="failed notice" role="alert">
              <Icon name="warning" />
              <span className="failed-text">{notice.text}</span>
              <button type="button" className="part failed-button" onClick={notice.press}>
                {notice.button}
              </button>
            </div>
          )}
        </div>
      </div>
      {children}
      <button type="button" className="part newest" data-seen={away} aria-label={chat.newest} disabled={!away} onClick={glide}>
        <Icon name="down" />
      </button>
      {total && <Scrollbar {...total} scroller={scroller} />}
      {list}
    </div>
  );
}

function Tool({ icon, label, onPress }: { icon: IconName; label: string; onPress?: () => void }) {
  return (
    <button type="button" className="part message-tool" data-label={label} aria-label={label} aria-disabled={!onPress} onClick={onPress}>
      <Icon name={icon} />
    </button>
  );
}

/** A movement at the beginning plays once, and not again when the chat is shown again. */
function useFresh() {
  const [fresh, setFresh] = useState(true);
  useEffect(() => {
    const timer = setTimeout(() => setFresh(false), times.large + times.medium);
    return () => clearTimeout(timer);
  }, []);
  return fresh;
}

/** Lets a part grow or shrink from the height of the one that stood in its place. */
function useHeight(part: React.RefObject<HTMLElement | null>, before: React.RefObject<number>) {
  useLayoutEffect(() => {
    const own = part.current;
    if (!own) return;
    const [from, to] = [before.current, own.offsetHeight];
    if (from && from !== to && times.medium)
      own.animate([{ height: `${from}px`, overflow: "hidden" }, { height: `${to}px`, overflow: "hidden" }], { duration: times.medium, easing: `cubic-bezier(${look.curve.join(",")})` });
    return () => {
      before.current = own.offsetHeight;
    };
  }, [part, before]);
}

function Asked({ question, edits, ways }: { question: Question; edits: boolean; ways: Ways }) {
  const height = useRef(0);
  return (
    <>
      {question.pictures.map((selection) => (
        <Card key={selection.id} selection={selection} sent />
      ))}
      {edits ? (
        <Edit question={question} before={height} ways={ways} />
      ) : (
        <Bubble question={question} before={height} ways={ways} />
      )}
    </>
  );
}

interface Bubbles {
  question: Question;
  /** The height of what stood here before. */
  before: React.RefObject<number>;
  ways: Ways;
}

function Bubble({ question, before, ways }: Bubbles) {
  const fresh = useFresh();
  const part = useRef<HTMLDivElement>(null);
  const [back] = useState(() => before.current > 0);
  useHeight(part, before);
  return (
    <div className="said said-user" data-fresh={fresh && !back}>
      <div ref={part} className="bubble">
        {question.text}
      </div>
      <div className="message-tools">
        <CopyButton className="message-tool" label={chat.copy} text={question.text} />
        <Tool icon="edit" label={chat.edit} onPress={ways.by && ways.online ? () => ways.onEdit(question.id) : undefined} />
      </div>
    </div>
  );
}

/** A question back in its bubble. Sending it deletes everything after it. */
function Edit({ question, before, ways }: Bubbles) {
  const part = useRef<HTMLDivElement>(null);
  useHeight(part, before);
  const [text, setText] = useState(question.text);
  const field = useRef<HTMLTextAreaElement>(null);
  const { online, by, onEdit, onSend } = ways;
  const off = !text.trim() || !by || !online;
  const go = () => {
    if (off) return;
    onEdit(null);
    onSend(question.id, text);
  };
  useLayer(true, ".edit", () => onEdit(null), false);
  useEffect(() => {
    const own = field.current;
    own?.focus();
    own?.setSelectionRange(own.value.length, own.value.length);
  }, []);
  const press = (event: KeyboardEvent) => {
    if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) return;
    event.preventDefault();
    go();
  };
  return (
    <div className="said edited">
      <div ref={part} className="edit">
        <Field field={field} text={text} hint={chat["edit-question"]} onChange={setText} onKeyDown={press} />
        <div className="edit-buttons">
          <Button look="compact" onPress={() => onEdit(null)}>
            {texts.cancel}
          </Button>
          <Button look="main" off={off} onPress={go}>
            {chat.send}
          </Button>
        </div>
      </div>
    </div>
  );
}

/** A question that is asked by itself as soon as the running answer has ended. */
function Waiting({ question, by }: { question: Question; by: Chosen | null }) {
  const fresh = useFresh();
  return (
    <>
      {question.pictures.map((selection) => (
        <Card key={selection.id} selection={selection} sent />
      ))}
      <div className="said said-user said-waits" data-fresh={fresh}>
        <div className="bubble">{question.text}</div>
        <div className="queue-tools">
          <button type="button" className="part queue-now" disabled={!by} onClick={() => by && sendNow(question.id, by)}>
            {chat["send-now"]}
          </button>
          <button type="button" className="part queue-remove" aria-label={chat.unqueue} onClick={() => unqueue(question.id)}>
            <Icon name="close" />
          </button>
        </div>
      </div>
    </>
  );
}

/** What of an answer stands there already. Nobody waits for words that arrived while nobody looked. */
function useShown({ text, ended }: Answer, seen: boolean): { shown: string; over: boolean } {
  const pace = useRef<Pace>(null);
  if (!pace.current) {
    pace.current = new Pace();
    if (ended) pace.current.skip(text);
  }
  const [, draw] = useState(0);
  const latest = useRef({ text, ended });
  latest.current = { text, ended };
  const over = ended && pace.current.shown >= text.length;
  useEffect(() => {
    if (over) return;
    if (!seen || !times.small) {
      const show = () => {
        pace.current?.skip(latest.current.text);
        draw((count) => count + 1);
      };
      show();
      return;
    }
    let frame = 0;
    const step = (now: number) => {
      const { text: all } = latest.current;
      const from = pace.current?.shown ?? 0;
      // A formula needs its code first. Until then, the words before it may already appear.
      const until = canDrawFormulas() ? all : all.slice(0, Math.max(from, all.indexOf("$", from) < 0 ? all.length : all.indexOf("$", from)));
      pace.current?.step(until, now);
      if (pace.current?.shown !== from) draw((count) => count + 1);
      frame = requestAnimationFrame(step);
    };
    frame = requestAnimationFrame(step);
    return () => cancelAnimationFrame(frame);
  }, [over, seen, seen ? 0 : text]);
  return { shown: text.slice(0, pace.current.shown), over };
}

function Answered({ answer, seen, ways, onSources }: { answer: Answer; seen: boolean; ways: Ways; onSources: ShowSources }) {
  const reading = useRef<Reading>(null);
  reading.current ??= new Reading();
  const { shown, over } = useShown(answer, seen);
  const blocks = reading.current.read(shown, over);
  const [lively, setLively] = useState(!answer.ended);
  useEffect(() => {
    void loadFormulas();
  }, []);
  useEffect(() => {
    if (!over) return;
    const timer = setTimeout(() => setLively(false), times.large);
    return () => clearTimeout(timer);
  }, [over]);
  const { failure, sources } = answer;
  return (
    <div className="said said-model" data-over={over}>
      {blocks.length > 0 && (
        <div className="reply" data-writes={!answer.ended && !answer.searches}>
          <Blocks blocks={blocks} lively={lively} />
        </div>
      )}
      {!over && (!blocks.length || answer.searches) && <Waits searches={answer.searches} />}
      {over && failure && <Failed answer={answer} ways={ways} />}
      {over && sources.length > 0 && <Sources sources={sources} onShow={onSources} />}
      {over && answer.suggestions.length > 0 && <Suggestions drawn={answer.suggestions} />}
      {over && blocks.length > 0 && (
        <div className="message-tools">
          <CopyButton className="message-tool" label={chat.copy} text={answer.text} />
          <Tool icon="retry" label={chat.retry} onPress={ways.by && ways.online ? () => ways.by && retry(answer.id, ways.by) : undefined} />
          <Tool icon="fork" label={chat.fork} onPress={() => ways.onFork(answer.id)} />
        </div>
      )}
    </div>
  );
}

function Waits({ searches }: { searches: boolean }) {
  const fresh = useFresh();
  return (
    <div className="waits" data-fresh={fresh}>
      <span className="waits-globe" data-seen={searches}>
        <Icon name="globe" />
      </span>
      <Dots name={searches ? chat.searches : chat.waits} />
    </div>
  );
}

function Failed({ answer, ways }: { answer: Answer; ways: Ways }) {
  const fresh = useFresh();
  const { failure, provider } = answer;
  const left = useLeft(failure?.until);
  if (!failure) return null;
  const { why } = failure;
  const stopped = why === "stopped";
  return (
    <div className="failed-fold" data-fresh={fresh}>
      <div className="failed" data-stopped={stopped} role={stopped ? "status" : "alert"}>
        <Icon name={stopped ? "stop" : "warning"} />
        <span className="failed-text">{textOf(failure, provider, left)}</span>
        <Repair answer={answer} waits={left > 0} ways={ways} />
      </div>
    </div>
  );
}

/** The one button that helps after a failure. After a repair it asks again. */
function Repair({ answer, waits, ways: { online, by, onSettings, onSelect } }: { answer: Answer; waits: boolean; ways: Ways }) {
  const { provider } = answer;
  const why = answer.repaired ? "failed" : answer.failure?.why;
  if (why === "large" || why === "refused") return null;
  const repairs = {
    key: { text: chat["open-settings"], press: () => (repaired(["key"]), onSettings()) },
    credit: { text: chat["add-credit"], press: () => (repaired(["credit"]), void openLink(credit[provider] ?? "")) },
    model: { text: chat["select-model"], press: onSelect },
  };
  const repair = why === "key" || why === "credit" || why === "model" ? repairs[why] : null;
  const again = () => by && retry(answer.id, by);
  return (
    <button type="button" className="part failed-button" disabled={(!online && why !== "down") || waits || (!repair && !by)} onClick={repair?.press ?? again}>
      {why === "credit" && <Icon name="outside" />}
      {repair?.text ?? chat.retry}
    </button>
  );
}

const hostOf = (address: string) => {
  try {
    return new URL(address).hostname.replace(/^www\./, "");
  } catch {
    return address;
  }
};

type ShowSources = (sources: Source[] | null, line?: HTMLElement) => void;

function Sources({ sources, onShow }: { sources: Source[]; onShow: ShowSources }) {
  const show = (event: { currentTarget: HTMLElement }) => onShow(sources, event.currentTarget);
  return (
    <div className="sources">
      <button type="button" className="part sources-line" aria-haspopup="dialog" onMouseEnter={show} onFocus={show} onMouseLeave={() => onShow(null)} onBlur={() => onShow(null)}>
        {sources.length === 1 ? chat.source : chat.sources.replace("{count}", String(sources.length))}
      </button>
    </div>
  );
}

interface Shown {
  sources: Source[];
  /** Where the list begins, or where it ends if there is more room above its line. */
  top: number | null;
  bottom: number | null;
  most: number;
}

/** The list lies over the message box, so it is no part of the chat that scrolls. It shows while the pointer is on it or on its line. */
function useSources(talk: React.RefObject<HTMLDivElement | null>) {
  const [shown, setShown] = useState<Shown | null>(null);
  const [open, setOpen] = useState(false);
  const timer = useRef(0);
  const show: ShowSources = (sources, line) => {
    clearTimeout(timer.current);
    const window = talk.current?.parentElement;
    if (!sources || !line || !window || !talk.current) {
      // The pointer needs a moment to come from the line to the list.
      timer.current = globalThis.setTimeout(() => setOpen(false), times.small);
      return;
    }
    const [around, own, at] = [window.getBoundingClientRect(), talk.current.getBoundingClientRect(), line.getBoundingClientRect()];
    const [below, above] = [around.bottom - at.bottom, at.top - own.top];
    const down = below >= above || below > look.sizes.source * sources.length + look.sizes["sources-room"];
    const most = (down ? below : above) - look.sizes["sources-room"];
    const gap = look.sizes["sources-gap"];
    setShown({ sources, most, top: down ? at.bottom - own.top + gap : null, bottom: down ? null : own.bottom - at.top + gap });
    setOpen(true);
  };
  useEffect(() => () => clearTimeout(timer.current), []);
  const list = shown && (
    <div
      className="sources-list"
      role="dialog"
      aria-label={chat["source-list"]}
      data-open={open}
      style={{ top: shown.top ?? undefined, bottom: shown.bottom ?? undefined, maxHeight: shown.most }}
      onMouseEnter={() => clearTimeout(timer.current)}
      onMouseLeave={() => show(null)}
    >
      {shown.sources.map(({ title, address }) => (
        <button key={address} type="button" className="part source" disabled={!open} onClick={() => void openLink(address)}>
          <span className="source-title">{title}</span>
          <span className="source-host">{hostOf(address)}</span>
        </button>
      ))}
    </div>
  );
  return { list, show };
}
