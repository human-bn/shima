import type { ReactNode } from "react";
import "./parts.css";
import { Icon, type IconName } from "../icons";

interface Press {
  off?: boolean;
  onPress?: () => void;
}

type Look = "primary" | "secondary" | "compact" | "text" | "delete";

export function Button({ look, off = false, onPress, children }: Press & { look: Look; children: ReactNode }) {
  return (
    <button type="button" className={`part button ${look}`} disabled={off} onClick={onPress}>
      {children}
    </button>
  );
}

export function IconButton({ icon, name, off = false, onPress }: Press & { icon: IconName; name: string }) {
  return (
    <button type="button" className="part icon-button" aria-label={name} disabled={off} onClick={onPress}>
      <Icon name={icon} />
    </button>
  );
}

interface Choice<Value> {
  name: string;
  options: { value: Value; text: string; detail?: string }[];
  value: Value | null;
  onChoose?: (value: Value) => void;
}

export function Segmented<Value extends string>({ name, options, value, onChoose, tabs = false }: Choice<Value> & { tabs?: boolean }) {
  return (
    <div className="segmented" role={tabs ? "tablist" : "radiogroup"} aria-label={name}>
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          className="part"
          role={tabs ? "tab" : "radio"}
          {...{ [tabs ? "aria-selected" : "aria-checked"]: option.value === value }}
          onClick={() => onChoose?.(option.value)}
        >
          {option.text}
        </button>
      ))}
    </div>
  );
}

interface Mark {
  text: string;
  on: boolean;
  off?: boolean;
  onChange?: (on: boolean) => void;
}

export function RadioRow({ text, on, off = false, onChange }: Mark) {
  return (
    <button type="button" className="part row-box radio" role="radio" aria-checked={on} disabled={off} onClick={() => onChange?.(true)}>
      <span className="mark" aria-hidden="true" />
      {text}
    </button>
  );
}

export function CheckRow({ text, on, off = false, onChange }: Mark) {
  return (
    <button type="button" className="part row-box check" role="checkbox" aria-checked={on} disabled={off} onClick={() => onChange?.(!on)}>
      <span className="mark" aria-hidden="true">
        {on && <Icon name="check" />}
      </span>
      {text}
    </button>
  );
}

export function Switch({ text, on, off = false, onChange }: Mark) {
  return (
    <button type="button" className="part switch" role="switch" aria-label={text} aria-checked={on} disabled={off} onClick={() => onChange?.(!on)}>
      <span className="knob" aria-hidden="true" />
    </button>
  );
}

interface Text {
  name: string;
  value: string;
  empty?: string;
  wrong?: boolean;
  off?: boolean;
  search?: boolean;
  onType?: (text: string) => void;
}

export function Field({ name, value, empty = "", wrong = false, off = false, search = false, onType }: Text) {
  return (
    <label className="field" data-off={off}>
      {search && <Icon name="search" />}
      <input
        type="text"
        aria-label={name}
        aria-invalid={wrong}
        placeholder={empty}
        value={value}
        disabled={off}
        spellCheck={false}
        autoComplete="off"
        onChange={(event) => onType?.(event.target.value)}
      />
    </label>
  );
}

export function Dropdown<Value extends string>({
  name,
  options,
  value,
  empty,
  open,
  onOpen,
  onChoose,
}: Choice<Value> & { empty: string; open: boolean; onOpen?: () => void }) {
  const chosen = options.find((option) => option.value === value);
  return (
    <div className="dropdown">
      <button type="button" className="part picker" aria-haspopup="listbox" aria-expanded={open} aria-label={name} onClick={onOpen}>
        <span className="text" data-empty={!chosen}>
          {chosen?.text ?? empty}
        </span>
        <Icon name="down" />
      </button>
      {open && (
        <div className="menu" role="listbox" aria-label={name}>
          {options.map((option) => (
            <button
              key={option.value}
              type="button"
              className="part item"
              role="option"
              aria-selected={option.value === value}
              onClick={() => onChoose?.(option.value)}
            >
              <span className="text">{option.text}</span>
              {option.detail && <span className="detail">{option.detail}</span>}
              {option.value === value && <Icon name="check" />}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

export function Dots({ name }: { name: string }) {
  return (
    <span className="dots" role="status" aria-label={name}>
      <span />
      <span />
      <span />
    </span>
  );
}
