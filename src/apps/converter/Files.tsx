import { type CSSProperties, type FormEvent, useEffect, useRef, useState } from "react";
import { Icon } from "../../icons";
import look from "../../look.json";
import { Button, Folds } from "../../parts";
import texts from "../../texts.json";
import { addFiles, type Facts, removeFile, unlock, type useConverting } from "./converting";
import { Lines, useGrowth } from "./Lines";
import { Row } from "./Row";
import { type File, type Kind, placesOf, sizeOf } from "./types";

const { files: words } = texts;
const { unlock: unlocks } = words;

interface Props {
  state: ReturnType<typeof useConverting>;
  type: Kind | null;
  works: boolean;
  seen: boolean;
}

function wordsOf(held: NonNullable<Facts["held"]>) {
  if (held.what === "nothing") return held.ending ? words.nothing.replace("{type}", held.ending) : words["nothing-known"];
  if (held.what === "files") return held.count === 1 ? words["drop-file"] : words["drop-files"].replace("{count}", String(held.count));
  return held.what === "folder" ? words["drop-folder"] : words["too-many"];
}

/** The box at the left. It takes files by a click and by dropping them anywhere on the window. */
export function Files({ state, type, works, seen }: Props) {
  const { items, held, again, lit } = state;
  const places = placesOf(items, type);
  const { isFirst } = useGrowth(items.length);
  const isWrong = held?.what === "nothing";
  const isFull = held?.what === "too-many";
  // Over a list, only what cannot be dropped needs words.
  const tells = held && (!items.length || isWrong || isFull) ? held : null;
  return (
    <div className="converter-left" data-held={held !== null && !tells}>
      <button type="button" className="part converter-drop" data-look={tells ? (isWrong ? "wrong" : isFull ? "full" : "held") : undefined} data-seen={!items.length || tells !== null} inert={items.length > 0} onClick={addFiles}>
        {!isFull && <Icon name={isWrong ? "warning" : "upload"} />}
        <span className="converter-drop-title">{tells ? wordsOf(tells) : words.add}</span>
        {!tells && <span className="converter-drop-way">{words.way}</span>}
      </button>
      <div className="converter-list" data-first={isFirst} data-seen={items.length > 0 && !tells} inert={!items.length}>
        <Lines>
          <Folds items={places} keyOf={({ file }) => String(file.id)} moves={seen}>
            {({ file, off, label, note, isMade }) => {
              const isAgain = again.includes(file.id);
              const at = items.findIndex(({ id }) => id === file.id);
              return (
                <div className="file-arrives" style={{ "--at": Math.min(at, look.waits["file-most"]) } as CSSProperties}>
                  <Row
                    icon={isMade ? "check" : file.locked ? "lock" : "file"}
                    name={file.name}
                    label={label}
                    note={isAgain ? words.again : (note ?? (file.locked ? "" : sizeOf(file.size)))}
                    look={isAgain || lit.includes(file.id) ? "lit" : isMade ? "made" : off ? "off" : undefined}
                  >
                    {!works && (
                      <button type="button" className="part file-remove" aria-label={words.remove.replace("{name}", file.name)} onClick={() => removeFile(file.id)}>
                        <Icon name="close" />
                      </button>
                    )}
                  </Row>
                  <Folds items={file.locked ? locked : none} keyOf={String} moves={seen}>
                    {() => <Password file={file} />}
                  </Folds>
                </div>
              );
            }}
          </Folds>
        </Lines>
        <div className="converter-more">
          <Button look="text" off={works} onPress={addFiles}>
            <Icon name="add" />
            {words.more}
          </Button>
        </div>
      </div>
    </div>
  );
}

const locked = ["password"];
const none: string[] = [];

/** A locked PDF asks for its password as soon as it is added. It is never saved. */
function Password({ file }: { file: File }) {
  const [text, setText] = useState("");
  const [wrong, setWrong] = useState(false);
  const [checks, setChecks] = useState(false);
  const field = useRef<HTMLInputElement>(null);
  useEffect(() => field.current?.focus({ preventScroll: true }), []);
  const { id } = file;
  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (checks || !text) return;
    setChecks(true);
    const right = await unlock(id, text);
    setChecks(false);
    if (right) return setText("");
    setWrong(true);
    field.current?.select();
  };
  return (
    <form onSubmit={submit}>
      <div className="file-password">
        <label className="field">
          <input
            ref={field}
            type="password"
            aria-label={words.password}
            aria-invalid={wrong}
            value={text}
            readOnly={checks}
            autoComplete="off"
            onChange={(event) => {
              setText(event.target.value);
              setWrong(false);
            }}
          />
        </label>
        <Button look="secondary" off={checks} submits>
          {unlocks}
        </Button>
      </div>
      {wrong && (
        <div className="file-wrong" role="alert">
          {words["wrong-password"]}
        </div>
      )}
    </form>
  );
}
