import type {PagePayload, SerializedLinguiniContext} from './types.js';

export type PageMessages = Readonly<Record<number, unknown>>;

type PagePreparation = <Locale extends string>(
  context: SerializedLinguiniContext<Locale>,
  route: string | null | undefined
) => Promise<SerializedLinguiniContext<Locale>>;

// Both navigation and locale changes already import this module. Keep the
// callback here so a lazy page never needs to import the root layout loader.
export let prepareNavigation: PagePreparation | undefined;

/** Only owning page nodes register deferred navigation preparation. */
export function registerPagePreparation(callback: PagePreparation): void {
  prepareNavigation = callback;
}

export function pagePayloadUrl(payload: PagePayload, locale: string): string {
  return payload.url.slice(0,payload.url.lastIndexOf('/') + 1) + encodeURIComponent(locale) + '.js';
}

export async function loadPageMessages(url: string): Promise<PageMessages> {
  const module = await import(/* @vite-ignore */ url);
  const messages: unknown = module.messages;
  if (!messages || typeof messages !== 'object') throw new TypeError(`Invalid Linguini page payload ${url}`);
  return messages as PageMessages;
}
