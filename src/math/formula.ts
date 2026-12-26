import library from "mathquill";
import "./formula.css";

export interface Formula {
  latex(): string;
  focus(): void;
  remove(): void;
}

const { MathField } = library.getInterface(3);

export function formula(place: HTMLElement, onChange: () => void): Formula {
  const field = MathField(place, { handlers: { edit: onChange } });
  return {
    latex: () => field.latex(),
    focus: () => field.focus(),
    remove: () => field.revert(),
  };
}
