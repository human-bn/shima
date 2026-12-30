import { type Description, register } from "../apps";

/** Adds the app for the tests of the interface. The master app does not know it. */
register(
  import.meta.glob<Description>("../../tests/apps/*/app.json", { eager: true, import: "default" }),
  import.meta.glob("../../tests/apps/*/View.tsx"),
);
