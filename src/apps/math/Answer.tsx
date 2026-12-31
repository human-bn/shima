import { type ReactNode, useEffect, useRef, useState } from "react";
import { Icon } from "../../icons";
import look from "../../look.json";
import { library } from "../../system/bridge";
import texts from "../../texts.json";
import { type Answer as Given, alarming, boxes, listText, rangeText, type Shown, valueCopy, type Word } from "./answers";
import { Swap } from "./Swap";

const powers = (text: string) => {
  const [base, power] = text.split("^");
  return power === undefined ? text : [base, <sup key="power">{power}</sup>];
};

/** A name such as v_{0} or α, as it stands in a formula. */
export function Name({ name }: { name: string }) {
  const [letter = "", index] = name.replaceAll(/[{}]/g, "").split("_");
  return (
    <>
      <i>{letter}</i>
      {index && <sub>{index}</sub>}
    </>
  );
}

function Box({ content, long = false, children }: { content: string; long?: boolean; children: ReactNode }) {
  const [copied, setCopied] = useState(false);
  const timer = useRef(0);
  useEffect(() => () => clearTimeout(timer.current), []);
  const press = () => {
    library("math").copy(content);
    setCopied(true);
    clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setCopied(false), look.waits.copied);
  };
  return (
    <button type="button" className="answer" data-label={texts.copy} data-copied={copied} data-long={long} onClick={press}>
      <span className="answer-text">{children}</span>
    </button>
  );
}

function Long({ children }: { children: ReactNode }) {
  const place = useRef<HTMLSpanElement>(null);
  const [hidden, setHidden] = useState({ before: false, after: false });
  const see = () => {
    const part = place.current;
    if (!part) return;
    const over = part.scrollWidth - part.clientWidth;
    setHidden({ before: over > 1 && part.scrollLeft > 0, after: over > 1 && part.scrollLeft < over - 1 });
  };
  useEffect(see, [children]);
  return (
    <span ref={place} className="long tiled" data-across="true" data-before={hidden.before} data-after={hidden.after} onScroll={see}>
      <span>{children}</span>
    </span>
  );
}

const Fraction = ({ parts: [top, bottom] }: { parts: [string, string] }) => (
  <>
    {top.startsWith("-") && "−"}
    <span className="fraction">
      <span>{top.replace("-", "")}</span>
      <span>{bottom}</span>
    </span>
  </>
);

function Value({ value, asFraction }: { value: Shown; asFraction: boolean }) {
  const fraction = asFraction ? value.fraction : null;
  return (
    <Box content={valueCopy(value, asFraction)}>
      <Swap value={fraction ? "fraction" : "number"}>{fraction ? <Fraction parts={fraction} /> : powers(value.text)}</Swap>
    </Box>
  );
}

const Equals = ({ name }: { name: string | null }) => (
  <span className="equals">
    {name && (
      <>
        <Name name={name} />{" "}
      </>
    )}
    =
  </span>
);

function WordLine({ word, tall }: { word: Word; tall: boolean }) {
  return (
    <span className="word" role="status" data-tall={tall} data-word={word}>
      {alarming(word) && <Icon name="warning" />}
      <span>
        {texts.words[word]}
        {word === "every-number" && (
          <>
            {" "}
            <i>x</i>
          </>
        )}
      </span>
    </span>
  );
}

export const Dots = () => (
  <span className="answers" role="status" aria-label={texts.working}>
    <span className="dots">
      <span />
      <span />
      <span />
    </span>
  </span>
);

interface Props {
  answer: Given;
  asFraction: boolean;
  tall: boolean;
  onFraction: () => void;
}

export function Answer({ answer, asFraction, tall, onFraction }: Props) {
  if (answer.kind === "word") return <WordLine word={answer.word} tall={tall || answer.word === "endless"} />;
  if (answer.kind === "list") {
    const text = listText(answer.values, "text");
    return (
      <span className="answers">
        <span className="group" data-long="true">
          <Equals name={null} />
          <Box content={listText(answer.values, "copy")} long>
            <Long>{text}</Long>
          </Box>
        </span>
      </span>
    );
  }
  if (answer.kind === "ranges") {
    return (
      <span className="answers">
        {answer.stretches.map((stretch, place) => {
          const text = rangeText(answer.name, stretch);
          const [before, after] = text.split(answer.name);
          return [
            place > 0 && (
              <span key={`or ${text}`} className="answer-aside">
                {texts.or}
              </span>
            ),
            <Box key={text} content={text}>
              {before}
              <Name name={answer.name} />
              {after}
            </Box>,
          ];
        })}
      </span>
    );
  }
  const anyFraction = answer.groups.some(({ values }) => values.some((value) => value?.fraction));
  return (
    <span className="answers">
      {anyFraction && (
        <button type="button" className="fraction-button" data-label={texts["show-as-fraction"]} aria-label={texts["show-as-fraction"]} aria-pressed={asFraction} onClick={onFraction}>
          <span className="fraction">
            <span>a</span>
            <span>b</span>
          </span>
        </button>
      )}
      {answer.groups.map(({ name, values }) => (
        <span key={name} className="group">
          <Equals name={name} />
          {values.slice(0, boxes).map((value, place) =>
            value ? (
              <Value key={place} value={value} asFraction={asFraction} />
            ) : (
              <span key={place} className="answer-aside">
                {texts["undefined-value"]}
              </span>
            ),
          )}
          {values.length > boxes && <span className="answer-aside">{texts.more}</span>}
        </span>
      ))}
    </span>
  );
}
