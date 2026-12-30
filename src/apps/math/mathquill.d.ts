declare module "mathquill" {
  interface Field {
    latex(): string;
    latex(value: string): void;
    write(latex: string): void;
    focus(): void;
    setAriaLabel(name: string): unknown;
    revert(): void;
    moveToLeftEnd(): void;
    moveToRightEnd(): void;
  }
  interface Settings {
    autoCommands: string;
    autoOperatorNames: string;
    restrictMismatchedBrackets: boolean;
    spaceBehavesLikeTab: boolean;
    sumStartsWithNEquals: boolean;
    enableDigitGrouping: boolean;
    tripleDotsAreEllipsis: boolean;
    scrollAnimationDuration: number;
    handlers: Partial<Record<"edit" | "enter" | "upOutOf" | "downOutOf", () => void>>;
  }
  const library: {
    getInterface(version: 3): { MathField(place: HTMLElement, settings: Settings): Field };
  };
  export default library;
}
