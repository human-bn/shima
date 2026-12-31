import type { Facts, Provider } from "../apps";
import { Icon } from "../icons";
import { Folds } from "../parts";
import { nameOfProvider } from "../providers";
import { type From, KeyForm, LocalSource, SourceChoice } from "../source";
import texts from "../texts.json";

const words = texts["api-keys"];
const { values } = texts;
const free: Partial<Record<Provider, string>> = words.free;

interface Props {
  source: From;
  facts: Facts;
  /** Whether the user can see this. The field forgets a key as soon as the user leaves. */
  seen: boolean;
  onDelete: (provider: Provider) => void;
}

/** Where the answers come from: the keys of the providers, or a model on this computer. */
export function Source({ source, facts, seen, onDelete }: Props) {
  return (
    <section>
      <div className="section-title">{values["model-source"]}</div>
      <SourceChoice value={source} />
      <div className="key-well">
        {source === "local-model" ? (
          <LocalSource local={facts.nearby} seen={seen} />
        ) : (
          <>
            <div className="key-list" role="list" aria-label={words.saved}>
              <Folds items={facts.models} keyOf={({ provider }) => provider} moves={seen}>
                {({ provider, end, rejected }) => (
                  <div className="key-item" role="listitem" data-rejected={rejected}>
                    <div className="key-row">
                      <span className="setting-name">{nameOfProvider(provider)}</span>
                      <span className="key-end">{rejected ? words.rejected : `…${end}`}</span>
                      <button type="button" className="part key-remove" aria-label={words.remove.replace("{provider}", nameOfProvider(provider))} onClick={() => onDelete(provider)}>
                        <Icon name="close" />
                      </button>
                    </div>
                    {free[provider] && <div className="key-free">{free[provider]}</div>}
                  </div>
                )}
              </Folds>
            </div>
            <KeyForm key={String(seen)} />
          </>
        )}
      </div>
    </section>
  );
}
