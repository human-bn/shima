import { Icon } from "../../icons";
import { Folds } from "../../parts";
import texts from "../../texts.json";
import { chooseFolder, openStorage, type Result, showResults, type useConverting } from "./converting";
import { Lines, useGrowth } from "./Lines";
import { Row } from "./Row";
import { sizeOf } from "./types";

const { files: words } = texts;
const reasons = { damaged: words.damaged, unsupported: words.unsupported, unsaved: words.unsaved, password: words["password-needed"], slow: words.slow };

type Line = { key: string; line: true } | { key: string; line: false; result: Result };

/** The newest work stands on top, with a line between it and the older one. */
function linesOf(results: Result[]): Line[] {
  const batches = [...new Set(results.map(({ batch }) => batch))].toSorted((one, two) => two - one);
  return batches.flatMap((batch, at): Line[] => [
    ...(at ? [{ key: `line ${batch}`, line: true } as const] : []),
    ...results.filter((one) => one.batch === batch).map((result) => ({ key: String(result.id), line: false, result }) as const),
  ]);
}

export function Results({ state, seen }: { state: ReturnType<typeof useConverting>; seen: boolean }) {
  const { results, problem, folder } = state;
  const first = results.find(({ now }) => now === "unsaved") ?? results.find(({ now }) => now === "running");
  const { isFirst, isNewer } = useGrowth(results.length, Math.max(0, ...results.map(({ batch }) => batch)));
  return (
    <div className="converter-results" data-some={results.length > 0}>
      <div className="converter-none" data-seen={!results.length}>
        <Icon name="file" />
        <span>{words.results}</span>
      </div>
      <div className="converter-made" data-first={isFirst} data-newer={isNewer} data-seen={results.length > 0} inert={!results.length}>
        <Lines follows={first?.id}>
          <Folds items={linesOf(results)} keyOf={({ key }) => key} moves={seen}>
            {(own) => (own.line ? <div className="file-line-between" aria-hidden="true" /> : <One result={own.result} />)}
          </Folds>
        </Lines>
        {problem ? (
          <div className="converter-problem" role="alert">
            <span className="converter-problem-line">
              <Icon name="warning" />
              <span>{problem === "full" ? words.full : words.gone}</span>
            </span>
            <button type="button" className="part converter-wide" onClick={problem === "full" ? openStorage : chooseFolder}>
              {problem === "full" ? words["open-storage"] : words["choose-folder"]}
            </button>
          </div>
        ) : (
          <button type="button" className="part converter-wide converter-show" onClick={showResults}>
            <Icon name="folder" />
            {words.show.replace("{folder}", folder)}
          </button>
        )}
      </div>
    </div>
  );
}

function One({ result: { id, name, now, share, size } }: { result: Result }) {
  const wrong = now in reasons ? reasons[now as keyof typeof reasons] : null;
  return (
    <div data-item={id}>
      <Row
        icon={now === "done" ? "check" : wrong ? "warning" : "file"}
        name={name}
        note={wrong ?? (now === "done" ? sizeOf(size) : now === "running" ? `${Math.round(share * 100)}%` : words.waits)}
        look={now === "done" ? "done" : wrong ? "wrong" : now === "waiting" ? "waits" : undefined}
        {...(now === "running" ? { share } : {})}
      />
    </div>
  );
}
