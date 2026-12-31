import { useSyncExternalStore } from "react";
import type { Facts, Local, Model, Offer, Provider } from "../../apps";
import { keep, kept, whenEmpty } from "../../parts";
import { isLocal, type Maker, nameOfProvider } from "../../providers";
import { sourceOf } from "../../source";
import { library } from "../../system/bridge";
import texts from "../../texts.json";

/** Who answers. Without a model, the default one of the provider does. */
export interface Chosen {
  provider: Maker;
  model: string | null;
}

export const modelsOf = (offer: Offer): Model[] => [...offer.suggested, ...offer.others];

const defaultOf = ({ provider }: Offer): Chosen => ({ provider, model: null });

/** The model that answers now, or nothing if its key or the model itself is gone. */
export function answerer(offers: Offer[], chosen: Chosen | null): Answerer | null {
  const [first] = offers;
  const wanted = chosen ?? (first ? defaultOf(first) : null);
  if (!wanted) return null;
  const { provider: by, model } = wanted;
  const offer = offers.find(({ provider }) => provider === by);
  if (!offer) return null;
  const is = model === null ? offer.auto : modelsOf(offer).find(({ id }) => id === model);
  return is ? { ...wanted, is } : null;
}

const isOfHere = ({ provider }: Chosen) => isLocal(provider);
export const isSame = ({ provider, model }: Chosen, { provider: other, model: second }: Chosen) => provider === other && model === second;

/** The same on this computer. While its program is closed, a model still has its name. */
export function answererHere({ models, chosen }: Local, own: Chosen | null): Answerer | null {
  const wanted: Chosen | null = own && isOfHere(own) ? own : chosen;
  const is = wanted && models.find(({ provider, id }) => isSame(wanted, { provider, model: id }));
  return wanted && is ? { ...wanted, is } : null;
}

export type Answerer = Chosen & { is: Model };

export interface Answers {
  /** Whether a model on this computer answers. Then nothing goes to a provider. */
  here: boolean;
  by: Answerer | null;
  /** The program of the local model is closed. */
  down: boolean;
}

/** Who answers in a chat. The source in the settings decides, and then the chat, and then the last choice. */
export function answersOf({ settings, models, nearby }: Facts, own: Chosen | null, last: Chosen | null): Answers {
  if (sourceOf(settings.own.juno) !== "local-model") return { here: false, by: answerer(models, own && !isOfHere(own) ? own : last), down: false };
  const by = answererHere(nearby, own);
  const { provider: program } = by ?? {};
  const runs = nearby.models.some(({ provider, runs }) => runs && (!program || provider === program));
  return { here: true, by, down: nearby.looked && !runs };
}

export function nameOf(answers: ReturnType<typeof answerer>) {
  if (!answers) return texts.chat["select-model"];
  const { provider, model, is } = answers;
  return model === null ? `${nameOfProvider(provider)} ${texts.chat.auto}` : is.name;
}

export interface Found {
  provider: Provider;
  model: Model;
}

export function search(offers: Offer[], text: string): Found[] {
  const wanted = text.trim().toLowerCase();
  return offers.flatMap(({ provider, ...offer }) =>
    modelsOf({ provider, ...offer }).flatMap((model) => (model.name.toLowerCase().includes(wanted) ? [{ provider, model }] : [])),
  );
}

const { save, load } = library("juno");
interface Saved {
  chosen?: Chosen;
}

let now: Chosen | null = kept<Chosen>("chosen") ?? null;
keep("chosen", () => now);
const readers = new Set<() => void>();
const change = (next: Chosen | null) => {
  now = next;
  for (const read of readers) read();
};
if (!now) void load<Saved>().then((saved) => !now && saved?.chosen && change(saved.chosen));

const follow = (read: () => void) => {
  readers.add(read);
  return () => void readers.delete(read);
};
export const useChosen = () => useSyncExternalStore(follow, () => now);
export const chosen = () => now;

/** The choice holds for this chat and for new ones. */
export function choose(next: Chosen) {
  change(next);
  void save({ chosen: next } satisfies Saved);
}

whenEmpty(() => change(null));
