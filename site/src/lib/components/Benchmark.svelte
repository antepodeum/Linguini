<script lang="ts">
  import { base } from '$app/paths';
  import { ArrowUpRight, Box, ChartColumn, Table2, Trophy } from '@lucide/svelte';
  import { l } from '$linguini';
  import type { PageData } from '../../routes/$types';

  let { report, method }: { report: PageData['benchmark']; method: string } = $props();
  const metrics = $derived([
    { label: l.main.comparison.library, unit: 'KB', help: l.main.comparison.library_desc },
    { label: l.main.comparison.component, unit: 'KB', help: l.main.comparison.component_desc },
    { label: l.main.comparison.page, unit: 'KB', help: l.main.comparison.page_desc },
    { label: l.main.comparison.unused, unit: '%', help: l.main.comparison.unused_desc },
    { label: l.main.comparison.other_pages, unit: '%', help: l.main.comparison.pages_desc },
    { label: l.main.comparison.load, unit: 'ms', help: l.main.comparison.load_desc },
    { label: l.main.comparison.hydration, unit: 'ms', help: l.main.comparison.hydration_desc },
    { label: l.main.comparison.switch_time, unit: 'ms', help: l.main.comparison.switch_desc }
  ]);
  let metric = $state(2);
  let dynamic = $state(false);
  let table = $state(false);
  const libraries = $derived<Record<string, { name: string; color: string; icon?: string }>>({
    base: { name: l.main.comparison.base_app, color: '#7286a1' },
    linguini: { name: 'Linguini', color: '#b7dca3', icon: 'favicon.svg?v=2' },
    intlayer: { name: 'Intlayer', color: '#dadade', icon: 'benchmark/intlayer.svg' },
    '@intlayer/svelte-i18n': { name: '@intlayer/svelte-i18n', color: '#b69bff', icon: 'benchmark/intlayer.svg' },
    'paraglide-js': { name: 'Paraglide JS', color: '#e5a839', icon: 'benchmark/paraglide.webp' },
    'svelte-i18n': { name: 'svelte-i18n', color: '#ff5426', icon: 'benchmark/svelte-i18n.webp' },
    tolgee: { name: 'Tolgee', color: '#ec407a', icon: 'benchmark/tolgee.webp' },
    wuchale: { name: 'Wuchale', color: '#80dcd1', icon: 'benchmark/wuchale.webp' }
  });

  // Like Bloom, retain the static implementation when a library has no dynamic fixture.
  const rows = $derived.by(() => {
    const apps = report.rows.filter(item => item.mode === 'static');
    const variants = dynamic ? report.rows.filter(item => item.mode === 'dynamic') : [];
    return apps.map(app => variants.find(v => v.id === app.id) ?? app).sort((a, b) => {
      if (!table && a.id === 'base') return 1;
      if (!table && b.id === 'base') return -1;
      return (a.values[metric]?.[0] ?? Infinity) - (b.values[metric]?.[0] ?? Infinity);
    });
  });
  const maximum = $derived(Math.max(1, ...rows.map(row => row.values[metric]?.[0] ?? 0)));
  const competitors = $derived(rows.filter(row => row.id !== 'base' && row.mode === (dynamic ? 'dynamic' : 'static')));
  const lowest = $derived(metrics.map((_, i) => Math.min(...competitors.map(row => row.values[i]?.[0] ?? Infinity))));

  function wins(row: PageData['benchmark']['rows'][number], i: number) {
    return competitors.includes(row) && row.values[i]?.[0] === lowest[i];
  }

  function revealColumn(column: HTMLTableCellElement) {
    const table = column.closest('table')!;
    const viewport = table.parentElement!;
    const names = table.rows[0].cells[0];
    function reveal() {
      const left = names.getBoundingClientRect().right;
      const right = viewport.getBoundingClientRect().right;
      const bounds = column.getBoundingClientRect();
      if (bounds.left < left || bounds.right > right) viewport.scrollLeft += bounds.left - left;
    }
    const observer = new ResizeObserver(reveal);
    observer.observe(viewport);
    observer.observe(table);
    reveal();
    return () => observer.disconnect();
  }
</script>

{#snippet trophy()}
  <span class="winner" role="img" aria-label={l.main.comparison.best} title={l.main.comparison.best}>
    <Trophy size={15} aria-hidden="true"/>
  </span>
{/snippet}

<section id="benchmarks" aria-labelledby="comparison">
  <div class="caption">Benchmark Bloom · {report.date}</div>
  <div class="heading">
    <h2 id="comparison">{l.main.site.benchmarks}</h2>
    <code>Vite {report.vite} + Svelte {report.svelte}</code>
  </div>
  <div class="metrics" role="group" aria-labelledby="comparison">
    {#each metrics as item, i (item.label)}
      <button aria-pressed={metric === i} onclick={() => metric = i}>{item.label}</button>
    {/each}
  </div>
  <div class="controls-row">
    <div class="strategy" role="group" aria-label={l.main.comparison.strategy}>
      <button aria-pressed={!dynamic} onclick={() => dynamic = false}>{l.main.comparison.eager}</button>
      <button aria-pressed={dynamic} onclick={() => dynamic = true}>{l.main.comparison.lazy}</button>
    </div>
    <button class="toggle" onclick={() => table = !table}>
      {#if table}<ChartColumn size={17}/> {l.main.comparison.plot}
      {:else}<Table2 size={17}/> {l.main.comparison.table}{/if}
    </button>
  </div>

  {#snippet name(id: string, version: string | null, mode: string)}
    {@const library = libraries[id]}
    <span class="identity">
      <span class="icon" aria-hidden="true">
        {#if library.icon}
          <img src="{base}/icons/{library.icon}" alt="" width="22" height="22" loading="lazy" decoding="async" />
        {:else}
          <Box size={20} />
        {/if}
      </span>
      <span class="name">
        {library.name}{id === 'intlayer' ? ' *' : ''}
        <small>{version ?? 'Svelte ' + report.svelte}</small>
        {#if dynamic && mode === 'static' && id !== 'base'}<small>{l.main.comparison.eager}</small>{/if}
      </span>
    </span>
  {/snippet}

  {#if table}
    <div class="scroll" role="region" aria-label={l.main.comparison.table}>
      <table>
        <thead>
          <tr>
            <th scope="col">Svelte</th>
            {#each metrics as item, i (item.label)}
              <th scope="col" class:selected={metric === i} aria-sort={metric === i ? 'ascending' : undefined}
                {@attach metric === i ? revealColumn : undefined}>
                <button onclick={() => metric = i}>{item.label} <small>{item.unit}</small></button>
              </th>
            {/each}
          </tr>
        </thead>
        <tbody>
          {#each rows as row (row.id)}
            <tr data-library={row.id} style:--color={libraries[row.id].color}>
              <th scope="row">{@render name(row.id, row.version, row.mode)}</th>
              {#each row.values as value, i (i)}
                <td class:selected={i === metric} class:best={wins(row, i)}>
                  {#if wins(row, i)}{@render trophy()}{/if}{value?.[0] ?? '—'}
                </td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else}
    <ol aria-live="polite" aria-label={metrics[metric].label}>
      {#each rows as row (row.id)}
        {@const value = row.values[metric]}
        <li data-library={row.id} style:--color={libraries[row.id].color}>
          <div class="column">
            <span class="reading" class:best={wins(row, metric)}>
              {#if wins(row, metric)}{@render trophy()}{/if}<span>{value ? value[0] + ' ' + metrics[metric].unit : '—'}</span>
              <small>{value && value[2] !== value[1] ? value[1] + '–' + value[2] : ''}</small>
            </span>
            <div class="bar" style:--fraction={(value?.[0] ?? 0) / maximum}></div>
          </div>
          {@render name(row.id, row.version, row.mode)}
        </li>
      {/each}
    </ol>
  {/if}
  <div class="legend"><Trophy size={15} aria-hidden="true"/> {l.main.comparison.best}</div>
  <details>
    <summary>{l.main.comparison.details} · {metrics[metric].label}</summary>
    <p>{metrics[metric].help}</p>
  </details>
  <div class="notes">
    <div>
      <p>{l.main.comparison.variance}</p>
      <p>* {l.main.comparison.caveat}</p>
    </div>
    <a href={method}>{l.main.site.method} <ArrowUpRight size={16}/></a>
  </div>
</section>

<style>
  section { border-top: 1px solid var(--line); padding-block: clamp(54px, 6vw, 88px); }
  .heading, .controls-row, .toggle, .notes {
    display: flex; align-items: center; justify-content: space-between; gap: .6rem; flex-wrap: wrap;
  }
  code { color: var(--quiet); font-size: .85rem; }
  .metrics { display: grid; grid-template-columns: repeat(8, 1fr); margin: 1rem 0 1.5rem; }
  button { font-size: .9rem; font-weight: 480; min-height: 42px; }
  .metrics button {
    border-bottom: 2px solid var(--line); padding: .8rem .35rem; color: var(--quiet);
    hyphens: auto; overflow-wrap: anywhere;
  }
  button:hover { color: white; background: var(--wash); }
  .metrics button[aria-pressed=true] { border-color: var(--ink); color: var(--ink); }
  .strategy { display: flex; padding: 3px; border: 1px solid var(--line); border-radius: 10px; }
  .strategy button { border-radius: 7px; padding: .35rem .85rem; }
  .strategy button[aria-pressed=true] { background: var(--ink); color: var(--paper); }
  .toggle { padding: .4rem; border-radius: 6px; }
  ol { display: grid; grid-template-columns: repeat(8,minmax(0,1fr)); margin-block: 2rem; }
  section ol li { display: flex; flex-direction: column; padding: 0; border: 0; text-align: center; }
  .column { height: 255px; display: flex; flex-direction: column; justify-content: end; align-items: center; border-bottom: 1px solid var(--line); }
  .reading { font: .9rem/1.5 var(--mono); white-space: nowrap; padding-bottom: .65rem; }
  .reading small { min-height: 1.5em; }
  .bar { width: 52%; height: calc(var(--fraction) * 195px); background: var(--color); border-radius: 5px 5px 0 0; }
  .best, .legend { color: #ffda84; }
  .best { font-weight: 650; }
  .winner { display: inline-flex; vertical-align: -.14em; margin-right: .35rem; }
  .legend { display: flex; align-items: center; gap: .45rem; font-size: .85rem; margin-bottom: .45rem; }
  .identity { display: flex; align-items: center; gap: .55rem; }
  .icon {
    display: grid; place-items: center; flex: none; width: 32px; height: 32px; border-radius: 9px;
    background: color-mix(in srgb, var(--color) 13%, var(--paper));
  }
  .icon img { object-fit: contain; }
  [data-library="linguini"] .icon { background: transparent; }
  [data-library="linguini"] img { width: 90%; height: 90%; }
  .name { min-width: 0; font-size: .87rem; font-weight: 510; overflow-wrap: anywhere; }
  li .identity { flex-direction: column; padding: .85rem .22rem 0; }
  small { display: block; font: .74rem/1.5 var(--mono); color: var(--quiet); }
  .scroll { overflow-x: auto; margin-block: 1.5rem; scroll-padding-inline-start: 11rem; }
  table { width: 100%; font-size: .94rem; }
  tr { border-bottom: 1px solid var(--line); }
  th, td { padding: .7rem; text-align: right; }
  th:first-child {
    position: sticky; left: 0; background: var(--paper); text-align: left; min-width: 11rem;
    padding-left: 0; border-right: 1px solid var(--line);
  }
  tbody th:first-child { box-shadow: inset 3px 0 var(--color); padding-left: .65rem; }
  th button { text-align: right; min-width: 5.2rem; font-size: .83rem; }
  td { font-family: var(--mono); white-space: nowrap; }
  .selected { background: var(--wash); }
  summary { width: fit-content; cursor: pointer; font-size: .95rem; padding-block: .75rem; }
  details p, .notes p { font-size: .9rem; }
  .notes { margin-top: 1rem; font-size: .94rem; gap: 1.2rem; }
  .notes > div { max-width: 81ch; }
  @media (max-width: 1120px) {
    .metrics { grid-template-columns: repeat(4,1fr); }
    ol { display: block; }
    section ol li { flex-direction: row-reverse; align-items: center; padding: .7rem 0; text-align: left; border-bottom: 1px solid var(--line); }
    li .identity { flex-direction: row; width: 33%; padding: 0 .45rem 0 0; }
    .column { flex: 1; flex-direction: row-reverse; justify-content: space-between; height: auto; border: 0; }
    .reading { padding: 0; text-align: right; min-width: 12ch; }
    .bar { width: calc((100% - 12ch) * var(--fraction)); height: 9px; border-radius: 0 3px 3px 0; }
  }
  @media (max-width: 600px) {
    .heading { display: block; }
    .heading h2 { margin-bottom: .4rem; }
    .metrics { margin-bottom: 1rem; grid-template-columns: repeat(2, 1fr); }
    .metrics button { font-size: .85rem; padding: .6rem .15rem; }
    .strategy button, .toggle { font-size: .81rem; padding-inline: .5rem; }
    ol { margin-block: 1.2rem; }
    li .identity { width: 42%; gap: .4rem; }
    .name { font-size: .81rem; }
    .icon { width: 26px; height: 26px; border-radius: 7px; }
    .icon img { width: 19px; height: 19px; }
    .reading { font-size: .78rem; min-width: 11ch; }
    .bar { width: calc((100% - 10ch) * var(--fraction)); }
    small { font-size: .68rem; }
    th:first-child { min-width: 8.8rem; max-width: 8.8rem; }
    .scroll { scroll-padding-inline-start: 8.8rem; }
    th .identity { gap: .4rem; }
  }
  @media (max-width: 410px) {
    .scroll { container-type: inline-size; }
    th:not(:first-child) { min-width: calc(100cqw - 8.8rem); }
  }
</style>
