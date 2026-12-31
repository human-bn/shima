import { type ReactNode, useEffect, useLayoutEffect, useRef, useState } from "react";
import { Icon, type IconName } from "../../icons";
import { Dots, Scrollbar, type Total } from "../../parts";
import { library } from "../../system/bridge";
import texts from "../../texts.json";
import { times } from "../../times";
import { type Answer, type Message, type Question, retry, type Source } from "./asking";
import { Blocks, canDrawFormulas, loadFormulas } from "./Blocks";
import { Card } from "./Card";
import { Pace } from "./pace";
import { Reading } from "./reading";
import type { Selection } from "./selecting";

const { chat } = texts;
const { copy, openLink } = library("juno");

/** How near the end counts as the end. */
const NEAR = 8;

/** The messages of a chat, and below them the selections that wait. */
export function Talk({ messages, waiting, seen, online, children }: { messages: Message[]; waiting: Selection[]; seen: boolean; online: boolean; children?: ReactNode }) {
  const scroller = useRef<HTMLDivElement>(null);
  const inside = useRef<HTMLDivElement>(null);
  const follows = useRef(true);
  const [total, setTotal] = useState<Total | null>(null);
  const [away, setAway] = useState(false);

  const toEnd = () => {
    const part = scroller.current;
    if (part) part.scrollTop = part.scrollHeight;
  };
  useEffect(() => {
    const [part, all] = [scroller.current, inside.current];
    if (!part || !all) return;
    const see = () => {
      const { scrollTop, scrollHeight, clientHeight } = part;
      setTotal(scrollHeight > clientHeight ? { top: scrollTop / scrollHeight, share: clientHeight / scrollHeight } : null);
    };
    const scrolled = () => {
      follows.current = part.scrollHeight - part.scrollTop - part.clientHeight < NEAR;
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
  const count = messages.length + waiting.length;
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
    <div className="talk">
      <div ref={scroller} className="talk-scroll tiled">
        <div ref={inside} className="talk-list">
          {messages.map((one) => (one.from === "user" ? <Asked key={one.id} question={one} /> : <Answered key={one.id} answer={one} seen={seen} online={online} />))}
          {waiting.map((selection) => (
            <Card key={selection.id} selection={selection} />
          ))}
        </div>
      </div>
      {children}
      <button type="button" className="part newest" data-seen={away} aria-label={chat.newest} disabled={!away} onClick={toEnd}>
        <Icon name="down" />
      </button>
      {total && <Scrollbar {...total} scroller={scroller} />}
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

function Asked({ question }: { question: Question }) {
  return (
    <>
      {question.pictures.map((selection) => (
        <Card key={selection.id} selection={selection} sent />
      ))}
      <div className="said said-user">
        <div className="bubble">{question.text}</div>
        <div className="message-tools">
          <Tool icon="copy" label={chat.copy} onPress={() => copy(question.text)} />
          <Tool icon="edit" label={chat.edit} />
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

function Answered({ answer, seen, online }: { answer: Answer; seen: boolean; online: boolean }) {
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
        <div className="reply">
          <Blocks blocks={blocks} lively={lively} />
        </div>
      )}
      {!over && (!blocks.length || answer.searches) && <Waits searches={answer.searches} />}
      {over && failure && <Failed answer={answer} online={online} />}
      {over && sources.length > 0 && <Sources sources={sources} />}
      {over && blocks.length > 0 && (
        <div className="message-tools">
          <Tool icon="copy" label={chat.copy} onPress={() => copy(answer.text)} />
          <Tool icon="retry" label={chat.retry} onPress={() => retry(answer.id)} />
          <Tool icon="fork" label={chat.fork} />
        </div>
      )}
    </div>
  );
}

function Waits({ searches }: { searches: boolean }) {
  return (
    <div className="waits">
      {searches && <Icon name="globe" />}
      <Dots name={searches ? chat.searches : chat.waits} />
    </div>
  );
}

function Failed({ answer, online }: { answer: Answer; online: boolean }) {
  const why = answer.failure?.why;
  const stopped = why === "stopped";
  const text = stopped ? chat.stopped : why === "lost" ? chat.lost : chat.failed;
  return (
    <div className="failed" data-stopped={stopped} role={stopped ? "status" : "alert"}>
      <Icon name={stopped ? "stop" : "warning"} />
      <span className="failed-text">{text}</span>
      <button type="button" className="part failed-button" disabled={why === "lost" && !online} onClick={() => retry(answer.id)}>
        {chat.retry}
      </button>
    </div>
  );
}

const hostOf = (address: string) => {
  try {
    return new URL(address).hostname.replace(/^www\./, "");
  } catch {
    return address;
  }
};

/** The list shows while the pointer is on it or on its line. */
function Sources({ sources }: { sources: Source[] }) {
  return (
    <div className="sources">
      <button type="button" className="part sources-line" aria-haspopup="dialog">
        {sources.length === 1 ? chat.source : chat.sources.replace("{count}", String(sources.length))}
      </button>
      <div className="sources-list" role="dialog" aria-label={chat["source-list"]}>
        {sources.map(({ title, address }) => (
          <button key={address} type="button" className="part source" onClick={() => void openLink(address)}>
            <span className="source-title">{title}</span>
            <span className="source-host">{hostOf(address)}</span>
          </button>
        ))}
      </div>
    </div>
  );
}
