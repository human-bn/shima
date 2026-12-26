import { useEffect } from "react";
import shapes from "./pictures/shapes.json";
import step2 from "./pictures/step2.png";
import step8 from "./pictures/step8.png";
import "./Page.css";

const onWindows = import.meta.env.TAURI_ENV_PLATFORM === "windows";
const picture = onWindows ? step8 : step2;
const { shapes: parts } = onWindows ? shapes.step8 : shapes.step2;

export function Page({ onReady }: { onReady: () => void }) {
  useEffect(onReady, [onReady]);
  return (
    <>
      {parts.map(({ x, y, width, height, radius }) => (
        <div
          key={`${x} ${y}`}
          className="shape"
          style={{ left: x, top: y, width, height, borderRadius: radius }}
        />
      ))}
      <img className="picture" src={picture} alt="" />
    </>
  );
}
