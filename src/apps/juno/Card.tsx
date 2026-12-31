import { useEffect, useRef, useState } from "react";
import { Icon } from "../../icons";
import look from "../../look.json";
import { picture } from "../../system/bridge";
import texts from "../../texts.json";
import { times } from "../../times";
import { remove, type Selection } from "./selecting";

const { "picture-height": high, "picture-width": wide } = look.sizes;

/** One selection: its picture, its mode, the title of its window and its size. */
export function Card({ selection, sent = false }: { selection: Selection; sent?: boolean }) {
  const { id, mode, title, width, height } = selection;
  const canvas = useRef<HTMLCanvasElement>(null);
  const [goes, setGoes] = useState(false);
  useEffect(() => {
    const ratio = window.devicePixelRatio;
    let over = false;
    picture(id, Math.round(wide * ratio), Math.round(high * ratio)).then((block) => {
      const part = canvas.current;
      if (over || !part) return;
      const [across = 0, down = 0] = new Uint32Array(block, 0, 2);
      [part.width, part.height] = [across, down];
      part.style.width = `${across / ratio}px`;
      part.getContext("2d")?.putImageData(new ImageData(new Uint8ClampedArray(block, 8), across, down), 0, 0);
    });
    return () => {
      over = true;
    };
  }, [id]);
  const press = () => {
    setGoes(true);
    setTimeout(() => remove(id), times.medium);
  };
  return (
    <div className="card-fold" data-goes={goes}>
      <figure className="card" data-id={id} data-sent={sent}>
        <div className="card-picture" data-mode={mode}>
          <canvas ref={canvas} aria-label={title ?? ""} role="img" />
        </div>
        <figcaption>
          <Icon name={mode} />
          <span className="card-title">{title}</span>
          <span className="card-size">{`${width} × ${height}`}</span>
          {!sent && (
          <button type="button" className="part card-remove" data-label={texts.select.remove} aria-label={texts.select.remove} disabled={goes} onClick={press}>
            <Icon name="close" />
          </button>
          )}
        </figcaption>
      </figure>
    </div>
  );
}
