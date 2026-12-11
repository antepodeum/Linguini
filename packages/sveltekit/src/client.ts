import { page } from '$app/state';
import { goto } from '$app/navigation';
import {getRequestLocale} from '#linguini-request-locale';
export {getRequestLocale};

export type NavigationState = App.PageState;
export function navigate(href: string, options: Parameters<typeof goto>[1]): Promise<void> {
  return goto(href, options);
}

import { browser } from '$app/environment';
import type { LinguiniWebRouting } from '@antepodeum/linguini-web';
import { createLocaleControlWithNavigation, createLocaleControlWithTransports } from '@antepodeum/linguini-web/client';
import type { LocaleState, LocaleControlOptions, LocalePersistence, SetLocaleOptions } from '@antepodeum/linguini-web/client';

type ControlsOptions<Locale extends string> = Omit<LocaleControlOptions<Locale, NavigationState>, 'navigate'|'browser'>;

function kitControlOptions<Locale extends string>(options: ControlsOptions<Locale>) {
  return {
    ...options,
    browser,
    getRequestIdentity: options.getRequestIdentity ?? (() => page.data.linguini),
    navigate: (href: string, input: SetLocaleOptions<NavigationState>) => navigate(href,{
      replaceState: input.replaceState ?? false,
      invalidateAll: input.invalidateAll ?? true,
      keepFocus: input.keepFocus ?? true,
      noScroll: input.noScroll ?? true,
      state: input.state,
    }),
  };
}

export function createControls<Locale extends string>(web: LinguiniWebRouting<Locale>, state: LocaleState<Locale>, options: ControlsOptions<Locale> = {}) {
  return createLocaleControlWithNavigation<Locale, NavigationState>(web,state,kitControlOptions(options));
}

export function createControlsWithPersistence<Locale extends string>(
  web: LinguiniWebRouting<Locale>,
  state: LocaleState<Locale>,
  persistence?: LocalePersistence<Locale>,
  options: Omit<ControlsOptions<Locale>, 'persistLocale'> = {},
) {
  return createLocaleControlWithTransports<Locale, NavigationState>(web,state,{
    ...kitControlOptions<Locale>(options),
    persistence,
  });
}

import {createLocaleState as createSvelteLocaleState,createLinguiniRune as createSvelteLinguiniRune,createLocaleSetter as createSvelteLocaleSetter} from '@antepodeum/linguini-svelte';
import type {LocaleRuntime,LocaleStateOptions,MessageRuntime,LinguiniRune,LinguiniRuneOptions,LocaleSetter,LocaleState as SvelteLocaleState} from '@antepodeum/linguini-svelte';
import {prepareCurrentPageMessages} from './page.svelte.js';
export {getPageMessage} from './page.svelte.js';
export {createClientLoad} from './load.js';
export function createLocaleSetter<Locale extends string>(state: SvelteLocaleState<Locale>, options: Pick<LocaleStateOptions,'getRequestIdentity'> = {}): LocaleSetter<Locale> {
  return createSvelteLocaleSetter(state,{
    ...options,
    getRequestIdentity:options.getRequestIdentity ?? (() => page.data.linguini),
  });
}
export function createLinguiniRune<Locale extends string,Messages>(runtime: MessageRuntime<Locale,Messages>, state: SvelteLocaleState<Locale>, options: LinguiniRuneOptions<Locale> = {}): LinguiniRune<Locale,Messages> {
  return createSvelteLinguiniRune(runtime,state,{
    ...options,
    getRequestIdentity:options.getRequestIdentity ?? (() => page.data.linguini),
  });
}
export function createLocaleState<Locale extends string>(runtime: LocaleRuntime<Locale>, options: LocaleStateOptions = {}) {
  const state = createSvelteLocaleState(runtime, {
    ...options,
    getRequestIdentity: options.getRequestIdentity ?? (() => page.data.linguini),
  });
  if (browser) state.registerLocaleLoader(prepareCurrentPageMessages);
  return state;
}
export type {LocaleState,LinguiniRune,LinguiniRuneOptions,LocaleSetter} from '@antepodeum/linguini-svelte';
