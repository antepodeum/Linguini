<script lang="ts">
  import { ChevronDown, Globe2 } from '@lucide/svelte';
  import { locales, type Locale } from '$linguini';
  import { linguini, setLocale } from '$lib/linguini';

  let { label }: { label: string } = $props();
  let menu: HTMLDetailsElement;
  let trigger: HTMLElement;
  const labels: Record<Locale, string> = {
    en: 'English', ru: 'Русский', es: 'Español', fr: 'Français', de: 'Deutsch',
    it: 'Italiano', zh: '中文', pt: 'Português', 'pt-BR': 'Português (BR)'
  };

  function dismiss(event: Event) {
    if (menu.open && event.target instanceof Node && !menu.contains(event.target)) menu.open = false;
  }

  function close() {
    menu.open = false;
    trigger.focus({ preventScroll: true });
  }
</script>

<svelte:window
  onpointerdown={dismiss}
  onfocusin={dismiss}
  onkeydown={(event) => { if (menu.open && event.key === 'Escape') close(); }}
/>
<details bind:this={menu} class="language">
  <summary bind:this={trigger} aria-label={label + ' · ' + labels[linguini.locale]}>
    <Globe2 size={17} /> {linguini.locale.toUpperCase()} <ChevronDown size={15}/>
  </summary>
  <div>
    {#each locales as locale (locale)}
      <a
        href={linguini.localizeHref('/', locale)}
        lang={locale}
        data-linguini-no-localize
        aria-current={linguini.locale === locale ? 'page' : undefined}
        onclick={(event) => {
          if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
          event.preventDefault();
          close();
          void setLocale(locale);
        }}
      >{labels[locale]}</a>
    {/each}
  </div>
</details>

<style>
  @media (prefers-reduced-motion: no-preference) {
    details[open]::details-content { animation: open-menu 180ms ease-out; }
    summary :global(svg:last-child) { transition: transform 180ms; }
    details[open] summary :global(svg:last-child) { transform: rotate(180deg); }
    @keyframes open-menu { from { opacity: 0; transform: translateY(-5px); } }
  }
  .language { position: relative; }
  summary {
    list-style: none; display: flex; align-items: center; gap: .45rem;
    cursor: pointer; min-height: 44px; font-size: .875rem; font-weight: 600;
  }
  summary::-webkit-details-marker { display: none; }
  summary:hover, details[open] summary { color: white; }
  div {
    position: absolute; z-index: 4; right: 0; top: 100%; padding: 6px;
    background: var(--paper); border: 1px solid #555; border-radius: 12px;
    box-shadow: 0 10px 28px #0007; width: max-content; max-height: 70dvh; overflow: auto;
  }
  a { display: block; padding: 9px 16px; border-radius: 6px; }
  a:hover, a:focus-visible { background: var(--wash); }
  a[aria-current] { background: #424245; color: var(--ink); }
</style>
