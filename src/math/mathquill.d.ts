declare module "mathquill" {
  interface Field {
    latex(): string;
    latex(value: string): void;
    focus(): void;
    revert(): void;
  }
  const library: {
    getInterface(version: 3): {
      MathField(place: HTMLElement, settings: { handlers: { edit: () => void } }): Field;
    };
  };
  export default library;
}
