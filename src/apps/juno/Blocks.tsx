import { memo, type PointerEvent, type ReactNode, useLayoutEffect, useRef, useState } from "react";
import { Icon } from "../../icons";
import { library } from "../../system/bridge";
import texts from "../../texts.json";
import type { Block, Inline } from "./reading";

const { copy, openLink } = library("juno");

type Draw = typeof import("./formula").draw;
let drawing: Draw | null = null;
let loading: Promise<void> | null = null;

/** Formulas need much code, so it is loaded with the first question. */
export function loadFormulas(): Promise<void> {
  loading ??= import("./formula").then(({ draw }) => {
    drawing = draw;
  });
  return loading;
}
export const canDrawFormulas = () => drawing !== null;

const Formula = memo(function Formula({ text, display }: { text: string; display: boolean }) {
  const part = useRef<HTMLSpanElement>(null);
  useLayoutEffect(() => {
    if (part.current) drawing?.(text, part.current, display);
  }, [text, display]);
  return <span ref={part} className={display ? "formula-display" : "formula"} />;
});

/** While an answer arrives, each new word fades in. Later, the text is one piece again. */
function Words({ text, lively }: { text: string; lively: boolean }) {
  if (!lively) return text;
  return text.split(/(\s+)/).map((piece, at) =>
    piece.trim() ? (
      <span key={at} className="word">
        {piece}
      </span>
    ) : (
      piece
    ),
  );
}

function Line({ inside, lively }: { inside: Inline[]; lively: boolean }): ReactNode {
  return inside.map((one, at) => {
    const key = `${at}-${one.kind}`;
    if (one.kind === "text") return <Words key={key} text={one.text} lively={lively} />;
    if (one.kind === "break") return <br key={key} />;
    if (one.kind === "formula") return <Formula key={key} text={one.text} display={false} />;
    if (one.kind === "code")
      return (
        <code key={key} className="code-word">
          {one.text}
        </code>
      );
    const within = <Line inside={one.inside} lively={lively} />;
    if (one.kind === "strong") return <strong key={key}>{within}</strong>;
    if (one.kind === "em") return <em key={key}>{within}</em>;
    if (one.kind === "del") return <del key={key}>{within}</del>;
    if (one.kind === "link")
      return (
        <button key={key} type="button" className="part reply-link" onClick={() => void openLink(one.address)}>
          {within}
        </button>
      );
    return null;
  });
}

/** Something wider than the chat scrolls sideways by itself, with a bar below it. */
function Wide({ className, children }: { className: string; children: ReactNode }) {
  const part = useRef<HTMLDivElement>(null);
  const [bar, setBar] = useState<{ left: number; share: number } | null>(null);
  const see = () => {
    const { scrollLeft = 0, scrollWidth = 0, clientWidth = 0 } = part.current ?? {};
    const next = scrollWidth > clientWidth ? { left: scrollLeft / scrollWidth, share: clientWidth / scrollWidth } : null;
    setBar((before) => (before?.left === next?.left && before?.share === next?.share ? before : next));
  };
  useLayoutEffect(see);
  const grab = (event: PointerEvent<HTMLSpanElement>) => {
    const [scroller, own] = [part.current, event.currentTarget];
    if (!scroller) return;
    const [begin, before] = [event.clientX, scroller.scrollLeft];
    own.setPointerCapture(event.pointerId);
    own.onpointermove = ({ clientX }) => {
      scroller.scrollLeft = before + ((clientX - begin) / scroller.clientWidth) * scroller.scrollWidth;
    };
    own.onlostpointercapture = () => {
      own.onpointermove = null;
    };
  };
  return (
    <div className="wide">
      <div ref={part} className={className} onScroll={see}>
        {children}
      </div>
      {bar && (
        <div className="wide-bar">
          <span style={{ left: `${bar.left * 100}%`, width: `${bar.share * 100}%` }} onPointerDown={grab} />
        </div>
      )}
    </div>
  );
}

function Code({ language, text }: { language: string; text: string }) {
  return (
    <div className="code-block">
      <div className="code-bar">
        <span className="code-name">{language && language[0]?.toUpperCase() + language.slice(1)}</span>
        <button type="button" className="part card-remove" data-label={texts.chat["copy-code"]} aria-label={texts.chat["copy-code"]} onClick={() => copy(text)}>
          <Icon name="copy" />
        </button>
      </div>
      <Wide className="code-text">
        <pre>{text}</pre>
      </Wide>
    </div>
  );
}

const One = memo(function One({ block, lively }: { block: Block; lively: boolean }) {
  if (block.kind === "paragraph")
    return (
      <p>
        <Line inside={block.inside} lively={lively} />
      </p>
    );
  if (block.kind === "heading")
    return (
      <div className="reply-title" role="heading" aria-level={3}>
        <Line inside={block.inside} lively={lively} />
      </div>
    );
  if (block.kind === "formula") return <Formula text={block.text} display />;
  if (block.kind === "code") return <Code language={block.language} text={block.text} />;
  if (block.kind === "line") return <hr />;
  if (block.kind === "quote")
    return (
      <blockquote>
        <Blocks blocks={block.inside} lively={lively} />
      </blockquote>
    );
  if (block.kind === "list") {
    const items = block.items.map((item, at) => (
      <li key={at}>
        <Blocks blocks={item} lively={lively} />
      </li>
    ));
    return block.start === null ? <ul>{items}</ul> : <ol start={block.start}>{items}</ol>;
  }
  return (
    <div className="reply-table" role="table">
      {[block.head, ...block.rows].map((row, number) => (
        <div key={number} role="row">
          {row.map((cell, at) => (
            <span key={at} role={number ? "cell" : "columnheader"}>
              <Line inside={cell} lively={lively} />
            </span>
          ))}
        </div>
      ))}
    </div>
  );
});

/** Finished blocks keep their identity, so only the last one is drawn again. */
export function Blocks({ blocks, lively }: { blocks: Block[]; lively: boolean }) {
  return blocks.map((block, at) => (
    <One key={at} block={block} lively={lively && at >= blocks.length - 2} />
  ));
}
