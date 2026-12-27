<script lang="ts">
  import FrameworkPicker from './FrameworkPicker.svelte';
  import { base } from '$app/paths';
  import { Activity, ArrowUpRight, Box, ChartColumn, Square, SquareCheck, Table2, TriangleAlert, Trophy } from '@lucide/svelte';
  import { l } from '$linguini';
  import { assets } from '$lib/benchmarks/assets';
  import { frameworks, libraries } from '$lib/benchmarks/libraries';
  import { compare, reports, type Measurement, type Report } from '$lib/benchmarks/report';

  let { report: initial, method }: { report: Report; method: string } = $props();
  let metric = $state(2);
  let dynamic = $state(false);
  let scoped = $state(false);
  let table = $state(false);

  const getReport = $derived(reports(initial, assets));
  let selection = $state.raw<Report>();
  const report = $derived(selection ?? initial);
  let loading = $state('');
  let error = $state('');
  const runtime = $derived(frameworks[report.host] + ' ' + report.runtime);
  const scopeAvailable = $derived(!report.ssr && report.rows.some(row => row.mode.startsWith('scoped-')));
  const mode = $derived(report.ssr ? 'scoped-dynamic'
    : (scopeAvailable && scoped ? 'scoped-' : '') + (dynamic ? 'dynamic' : 'static'));
  const ranking = $derived(compare(report, mode, metric));
  const rows = $derived(ranking.rows);
  const maximum = $derived(Math.max(1, ...rows.map(row => row.values[metric]?.[0] ?? 0)));
  const hasWinner = $derived(table ? ranking.ranked.some(Boolean) : ranking.ranked[metric]);
  const timingKeys = ['e2ePageLoad', 'hydration', 'e2e'];

  async function selectHost(host: string) {
    loading = host;
    error = '';
    try {
      const result = await getReport(host);
      if (loading === host) selection = result;
    } catch {
      if (loading === host) error = host;
    } finally {
      if (loading === host) loading = '';
    }
  }

  function noisy(row: Measurement, index: number) {
    return index >= 5 && row.noisy?.includes(timingKeys[index - 5]);
  }

  const metrics = $derived([
    ...report.ssr ? [
      { label: 'HTML', unit: 'KiB', help: l.main.comparison.html_desc },
      { label: l.main.comparison.files, unit: '', help: l.main.comparison.files_desc }
    ] : [
      { label: l.main.comparison.library, unit: 'KiB', help: l.main.comparison.library_desc },
      { label: l.main.comparison.component, unit: 'KiB', help: l.main.comparison.component_desc({ count: report.componentCount }) }
    ],
    { label: report.ssr ? 'JavaScript' : l.main.comparison.page, unit: 'KiB', help: l.main.comparison.page_desc },
    { label: l.main.comparison.unused, unit: '%', help: l.main.comparison.unused_desc },
    { label: l.main.comparison.other_pages, unit: '%', help: l.main.comparison.pages_desc },
    { label: l.main.comparison.load, unit: 'ms', help: l.main.comparison.load_desc },
    { label: l.main.comparison.hydration, unit: 'ms', help: l.main.comparison.hydration_desc },
    { label: l.main.comparison.switch_time, unit: 'ms', help: l.main.comparison.switch_desc }
  ]);
  const unranked = $derived(metrics
    .filter((_, i) => (table || metric === i) && !ranking.ranked[i])
    .map(item => item.label));

  function rankingViewport(node: HTMLElement) {
    $effect(() => {
      if (ranking.rows.length) node.scrollTop = 0;
      function update() {
        const scrollable = node.scrollHeight > node.clientHeight || node.scrollWidth > node.clientWidth;
        if (scrollable) node.tabIndex = 0;
        else node.removeAttribute('tabindex');
      }
      const observer = new ResizeObserver(update);
      observer.observe(node);
      for (const child of node.children) observer.observe(child);
      update();
      return () => observer.disconnect();
    });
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
  <div class="heading">
    <h2 id="comparison">{l.main.site.benchmarks}</h2>
    <FrameworkPicker selected={report.host} {loading} select={selectHost} />
  </div>
  <div class="metadata">
    <span>Benchmark Bloom · {report.date}</span>
    <span aria-live="polite">
      {#if loading}
        {l.main.comparison.loading} · {frameworks[loading]}
      {:else}
        {report.vite ? 'Vite ' + report.vite + ' + ' : ''}{runtime}
      {/if}
    </span>
  </div>
  {#if error}
    <p role="alert">
      {l.main.comparison.failed} · {frameworks[error]}
      <button onclick={() => selectHost(error)}>{l.main.comparison.retry}</button>
    </p>
  {/if}
  <div class="metrics" role="group" aria-labelledby="comparison">
    {#each metrics as item, i (i)}
      <button aria-pressed={metric === i} onclick={() => metric = i}>{item.label}</button>
    {/each}
  </div>
  <div class="controls-row">
    {#if report.ssr}
      <span class="delivery">SSR · {l.main.comparison.scoped} · {l.main.comparison.lazy}</span>
    {:else}
      <div class="strategy" role="group" aria-label={l.main.comparison.strategy}>
        <button aria-pressed={!dynamic} onclick={() => dynamic = false}>{l.main.comparison.eager}</button>
        <button aria-pressed={dynamic} onclick={() => dynamic = true}>{l.main.comparison.lazy}</button>
      </div>
    {/if}
    {#if scopeAvailable}
      <button class="scope" aria-pressed={scoped} onclick={() => scoped = !scoped}>
        {#if scoped}<SquareCheck size={17}/>{:else}<Square size={17}/>{/if}
        {l.main.comparison.scoped}
      </button>
    {/if}
    <button class="toggle" aria-label={table ? l.main.comparison.plot : l.main.comparison.table} onclick={() => table = !table}>
      {#if table}<ChartColumn size={17}/> <span>{l.main.comparison.plot}</span>
      {:else}<Table2 size={17}/> <span>{l.main.comparison.table}</span>{/if}
    </button>
  </div>

  {#snippet name(row: Measurement)}
    {@const { id, version } = row}
    {@const library = libraries[id]}
    <span class="identity">
      <span class={['icon', { dark: library.dark }]} aria-hidden="true">
        {#if library.icon}
          <img src="{base}/icons/{library.icon}" alt="" width="22" height="22" loading="lazy" decoding="async" />
        {:else}
          <Box size={20} />
        {/if}
      </span>
      <span class="name">
        {id === 'base' ? l.main.comparison.base_app : library.name ?? id}
        {#if row.failed}
          <span class="warning" role="img" aria-label={l.main.comparison.caveat} title={l.main.comparison.caveat}><TriangleAlert size={14}/></span>
        {/if}
        <small>{id === 'base' ? runtime : version ?? l.main.comparison.unavailable}</small>
      </span>
    </span>
  {/snippet}

  {#snippet variation()}
    <span class="noisy" role="img" aria-label={l.main.comparison.variance} title={l.main.comparison.variance}><Activity size={13}/></span>
  {/snippet}

  {#if table}
    <div {@attach rankingViewport} class="scroll reveal" role="region" aria-label={l.main.comparison.table}>
      <table data-report={report.host}>
        <thead>
          <tr>
            <th scope="col">{frameworks[report.host]}</th>
            {#each metrics as item, i (i)}
              <th scope="col" class={{ selected: metric === i }} aria-sort={!report.ssr && metric === i ? 'other' : undefined}
                {@attach metric === i ? revealColumn : undefined}>
                <button aria-pressed={metric === i} onclick={() => metric = i}>{item.label} <small>{item.unit}</small></button>
              </th>
            {/each}
          </tr>
        </thead>
        <tbody>
          {#each rows as row (row.id)}
            <tr data-library={row.id} style:--color={libraries[row.id].color}>
              <th scope="row">{@render name(row)}</th>
              {#each row.values as value, i (i)}
                <td class={{ selected: i === metric, best: ranking.wins(row, i) }}>
                  {#if noisy(row, i)}{@render variation()} {/if}{#if ranking.wins(row, i)}{@render trophy()}{/if}{value?.[0] ?? '—'}
                </td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else}
    <ol {@attach rankingViewport} data-report={report.host} class={["reveal", { dense: report.ssr || rows.length > 8 }]} aria-live="polite" aria-label={metrics[metric].label}>
      {#each rows as row (row.id)}
        {@const value = row.values[metric]}
        <li data-library={row.id} style:--color={libraries[row.id].color}>
          <div class="column" style:--fraction={(value?.[0] ?? 0) / maximum}>
            <span class={['reading', { best: ranking.wins(row, metric) }]}>
              {#if ranking.wins(row, metric)}{@render trophy()}{/if}<span>{value ? value[0] + ' ' + metrics[metric].unit : '—'}</span>
              <small>{#if noisy(row, metric)}{@render variation()}{/if}{value && value[2] !== value[1] ? value[1] + '–' + value[2] : ''}</small>
            </span>
            <div class="bar"></div>
          </div>
          {@render name(row)}
        </li>
      {/each}
    </ol>
  {/if}
  <div class="legend">
    {#if hasWinner}
      <span class="best">{@render trophy()} {l.main.comparison.best}</span>
    {/if}
    {#if report.ssr}
      <span>{l.main.comparison.baseline}</span>
    {:else if unranked.length}
      <span>{unranked.join(', ')} · {l.main.comparison.solo}</span>
    {/if}
    {#if rows.some(row => row.failed)}
      <span><TriangleAlert size={15} aria-hidden="true"/> {l.main.comparison.caveat}</span>
    {/if}
    {#if rows.some(row => table ? row.noisy?.length : noisy(row, metric))}
      <span><Activity size={15} aria-hidden="true"/> {l.main.comparison.variance}</span>
    {/if}
    {#if rows.some(row => table ? row.values.includes(null) : !row.values[metric])}
      <span>— {l.main.comparison.unavailable}</span>
    {/if}
  </div>
  <div class="notes">
    <details>
      <summary>{l.main.comparison.details} · {metrics[metric].label}</summary>
      <p>{metrics[metric].help}</p>
    </details>
    <a href={method}>{l.main.site.method} <ArrowUpRight size={16}/></a>
  </div>
</section>

<style>
  section { border-top: 1px solid var(--line); padding-block: clamp(54px, 6vw, 88px); }
  .heading h2 { margin: 0; }
  .heading, .controls-row, .toggle, .notes {
    display: flex; align-items: center; justify-content: space-between; gap: .6rem; flex-wrap: wrap;
  }
  .metrics { grid-auto-rows: 1fr; display: grid; grid-template-columns: repeat(8, 1fr); margin: 1rem 0 1.5rem; }
  button { font-size: .9rem; font-weight: 480; min-height: 44px; }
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
  ol, .scroll {
    height: 34rem; overflow: auto; margin-block: 1.5rem;
    background:
      linear-gradient(var(--paper), transparent) top / 100% 3rem local,
      linear-gradient(transparent, var(--paper)) bottom / 100% 3rem local,
      linear-gradient(#0009, transparent) top / 100% 1rem scroll,
      linear-gradient(transparent, #0009) bottom / 100% 1rem scroll;
    background-repeat: no-repeat;
    scrollbar-width: thin; scrollbar-color: var(--quiet) transparent;
  }
  thead { position: sticky; top: 0; z-index: 1; background: var(--paper); }
  .controls-row { min-height: 52px; }
  .legend { min-height: 3.8em; align-content: start; }
  @media (prefers-reduced-motion: no-preference) {
    section:not(:has(button:focus-visible)) :is(.reading, .bar) {
      transition: transform 230ms cubic-bezier(.22, 1, .36, 1);
    }
  }
  section ol li {
    display: grid; grid-template-columns: 33% 1fr 7.6rem; align-items: center;
    padding: .7rem 0; border: 0; border-bottom: 1px solid var(--line);
  }
  li[data-library="base"] { margin-top: .65rem; }
  tr[data-library="base"] { border-top: 2px solid var(--line); }
  li .identity { grid-area: 1 / 1; padding-right: .5rem; }
  .column { display: contents; }
  .reading { grid-area: 1 / 3; text-align: right; font: .9rem/1.5 var(--mono); white-space: nowrap; }
  .reading small { display: flex; align-items: center; justify-content: end; gap: .35rem; }
  .bar {
    grid-area: 1 / 2; background: var(--color); width: 100%;
    transform-origin: left; transform: scaleX(var(--fraction));
    height: 9px; border-radius: 0 3px 3px 0;
  }
  .best { color: #ffda84; font-weight: 650; }
  .winner { display: inline-flex; vertical-align: -.14em; margin-right: .35rem; }
  .legend { display: flex; align-items: center; flex-wrap: wrap; gap: .6rem 1.25rem; color: var(--quiet); font-size: .85rem; margin-bottom: .45rem; }
  .identity { display: flex; align-items: center; gap: .55rem; }
  .icon {
    display: grid; place-items: center; flex: none; width: 32px; height: 32px; border-radius: 9px;
    background: color-mix(in srgb, var(--color) 13%, var(--paper));
  }
  .icon img { object-fit: contain; }
  [data-library="linguini"] img { width: 90%; height: 90%; }
  .name { min-width: 0; font-size: .87rem; font-weight: 510; overflow-wrap: anywhere; }
  .icon.dark img { filter: invert(1); }
  small { display: block; font: .74rem/1.5 var(--mono); color: var(--quiet); }
  .scroll { scroll-padding-inline-start: 11rem; }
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
  [role=alert] button { text-decoration: underline; text-underline-offset: .3em; }
  [role=alert] button { margin-left: .4rem; color: var(--ink); }
  .metadata { display: flex; justify-content: space-between; gap: .3rem; flex-wrap: wrap; margin-block: 1.2rem; }
  .scope { display: flex; align-items: center; gap: .45rem; color: var(--quiet); padding-inline: .5rem; border-radius: 6px; }
  .scope[aria-pressed=true] { color: var(--ink); }
  .delivery { font-size: .88rem; color: var(--quiet); }
  .toggle { margin-left: auto; }
  td .noisy { margin-right: .35rem; }
  .name .warning, .legend :global(svg.lucide-triangle-alert) { color: #ffba89; }
  .warning, .noisy { display: inline-flex; vertical-align: middle; }
  .noisy { color: var(--quiet); }
  .legend :global(svg) { flex-shrink: 0; }
  .legend span { display: inline-flex; align-items: center; gap: .4rem; }
  .legend .best { font-weight: 500; }
  .notes { align-items: baseline; }
  .notes a { white-space: nowrap; }
  .notes details { max-width: 71ch; }
  @media (max-width: 1190px) {
    .heading { align-items: flex-start; flex-direction: column; }
  }
  @media (max-width: 850px) {
    .metadata { font-size: .75rem; margin-block: .85rem; }
    .notes { gap: .4rem; }
    .legend { gap: .45rem 1rem; }
  }
  @media (max-width: 500px) {
    .scope { padding-inline: 0; font-size: .82rem; }
    .controls-row { gap: .3rem; }
    .toggle span { display: none; }
    .toggle { min-width: 44px; justify-content: center; }
  }
  @media (max-width: 1120px) {
    .metrics { grid-template-columns: repeat(4,1fr); }
  }
  @media (min-width: 1121px) {
    ol, .scroll { height: 24rem; }
    ol:not(.dense) { display: grid; grid-auto-flow: column; grid-auto-columns: minmax(0,1fr); }
    ol:not(.dense) li { display: flex; flex-direction: column; align-items: stretch; padding: 0; border: 0; text-align: center; }
    ol:not(.dense) li[data-library="base"] { border-inline-start: 1px solid var(--line); margin-top: 0; }
    ol:not(.dense) .column {
      height: 255px; display: flex; flex-direction: column; justify-content: end;
      align-items: center; border-bottom: 1px solid var(--line);
    }
    ol:not(.dense) .reading { transform: translateY(calc((1 - var(--fraction)) * 195px)); text-align: center; padding-bottom: .65rem; }
    ol:not(.dense) .reading small { min-height: 1.5em; justify-content: center; }
    ol:not(.dense) .bar { width: min(52%, 6rem); height: 195px; transform-origin: bottom; transform: scaleY(var(--fraction)); border-radius: 5px 5px 0 0; }
    ol:not(.dense) .identity { flex-direction: column; padding: .85rem .22rem 0; }
    .dense li { grid-template-columns: 23% 1fr 15rem; padding-block: .4rem; }
    .dense .reading { display: flex; align-items: center; justify-content: end; }
    .dense .reading small { min-width: 9em; }
    .dense .bar { height: 13px; }
  }
  @media (max-width: 600px) {
    ol, .scroll { height: 39rem; }
    .heading { display: block; }
    .heading h2 { margin-bottom: .4rem; }
    .metrics { margin-bottom: 1rem; grid-template-columns: repeat(2, 1fr); }
    .metrics button { font-size: .85rem; padding: .6rem .15rem; }
    .strategy button, .toggle { font-size: .81rem; padding-inline: .5rem; }
    .legend { min-height: 6.8em; }
    .metadata { flex-direction: column; align-items: start; }
    section ol li { grid-template-columns: minmax(0,1fr) 7rem; row-gap: .55rem; }
    li .identity { gap: .4rem; }
    .reading { grid-column: 2; font-size: .82rem; }
    .bar { grid-area: 2 / 1 / 3 / -1; height: 5px; border-radius: 2px; }
    .name { font-size: .81rem; }
    .icon { width: 26px; height: 26px; border-radius: 7px; }
    .icon img { width: 19px; height: 19px; }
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
