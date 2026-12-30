import { Component, type ReactNode } from "react";

/** A fault inside an app leaves only this app empty, and the next change tries again. */
export class Shield extends Component<{ children: ReactNode }, { broken: boolean }> {
  state = { broken: false };

  static getDerivedStateFromError() {
    return { broken: true };
  }

  componentDidUpdate(before: { children: ReactNode }) {
    if (this.state.broken && before.children !== this.props.children) this.setState({ broken: false });
  }

  render() {
    return this.state.broken ? null : this.props.children;
  }
}
