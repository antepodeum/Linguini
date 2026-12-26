<script lang="ts">
  import { ArrowUpRight } from '@lucide/svelte';
  import { l } from '$linguini';
  import type { PageData } from '../../routes/$types';

  let { report, method }: { report: PageData['benchmark']; method: string } = $props();
  const metrics = $derived({
    gzip: 'Gzip', br: 'Brotli', bytes: 'JS', ms: l.main.site.renders
  });
  const labels = $derived<Record<string, string>>({
    native: l.main.site.native,
    linguini: 'Linguini',
    scoped: 'i18next · ' + l.main.site.scoped,
    eager: 'i18next · ' + l.main.site.all
  });
  let metric = $state<keyof typeof metrics>('gzip');
  let size = $state(8);
  const rows = $derived(report.results.find(item => item.size === size)!.rows);
  const max = $derived(Math.max(...rows.map(row => row[metric])));
</script>

<section id="benchmarks" aria-labelledby="comparison">
  <div class="caption">{l.main.site.benchmarks}</div>
  <h2 id="comparison">{l.main.site.cost}</h2>
  <div class="options">
    <div class="choice">
      {l.main.site.samples}
      <div class="buttons">
        {#each report.results as scenario (scenario.size)}
          <button aria-pressed={size === scenario.size} onclick={() => size = scenario.size}>{scenario.size}</button>
        {/each}
      </div>
    </div>
    <div class="buttons">
      {#each Object.entries(metrics) as [key, name] (key)}
        <button aria-pressed={metric === key} onclick={() => metric = key as keyof typeof metrics}>{name}</button>
      {/each}
    </div>
  </div>
  <table aria-live="polite">
    <thead>
      <tr>
        <th scope="col">Vite {report.versions.vite}</th>
        <th scope="col">{metrics[metric]}</th>
        <th scope="col">{l.main.site.pages}</th>
        <th scope="col">{l.main.site.languages}</th>
      </tr>
    </thead>
    <tbody>
      {#each rows as row (row.id)}
        <tr class:highlight={row.id === 'linguini'}>
          <th scope="row">{labels[row.id]}</th>
          <td>
            <div class="measurement">
              <div class="track"><div style:width={row[metric] / max * 100 + '%'}></div></div>
              <span>{row[metric]} {metric === 'ms' ? 'ms' : 'B'}</span>
            </div>
          </td>
          <td>{row.otherPage ? '✓' : '—'}</td>
          <td>{row.otherLocale ? '✓' : '—'}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  <div class="notes">
    <div>
      <p>{l.main.site.explanation}</p>
      <code>Linguini {report.versions.linguini} · i18next {report.versions.i18next} · Node {report.versions.node}</code>
    </div>
    <a href={method}>{l.main.site.method} <ArrowUpRight size={16}/></a>
  </div>
</section>

<style>
  section { border-top: 1px solid var(--line); padding-block: clamp(54px, 6vw, 88px); }
  .options, .choice, .notes, .measurement {
    display: flex; align-items: center; justify-content: space-between; gap: 1rem;
  }
  .options, .choice, .notes { flex-wrap: wrap; }
  .options { margin-block: 2rem 1rem; }
  .choice, .notes { font-size: .95rem; }
  .buttons {
    display: inline-flex; gap: 3px; border: 1px solid var(--line);
    background: #1d1d20; border-radius: 10px; padding: 3px;
  }
  button { padding: .5rem .85rem; min-width: 44px; font-size: .9rem; font-weight: 500; border-radius: 7px; }
  button:hover { background: var(--wash); }
  button[aria-pressed=true] { background: var(--ink); color: var(--paper); }
  table { width: 100%; font-size: 1rem; }
  tr { border-bottom: 1px solid var(--line); }
  th, td { padding: 1.25rem .4rem; text-align: center; }
  th { font-weight: 490; }
  th:first-child { text-align: left; padding-left: 0; width: 24%; }
  thead th { color: var(--quiet); font-size: .85rem; }
  :is(td, th):nth-child(2) { width: 49%; text-align: right; }
  .measurement { font: .9rem var(--mono); white-space: nowrap; }
  .measurement span { min-width: 9ch; }
  .track { flex: 1; background: var(--wash); }
  .track div { height: 8px; background: #9c9ca3; }
  .highlight .track div { background: #b7dca3; }
  .highlight { color: #b7dca3; }
  .notes { margin-top: 1.5rem; }
  .notes div { max-width: 72ch; }
  .notes p { font-size: .95rem; }
  code { display: block; font-size: .8rem; color: var(--quiet); margin-top: .6rem; }
  @media (max-width: 800px) {
    table { font-size: .9rem; }
    th, td { padding: 1rem .25rem; }
    thead th { font-size: .77rem; }
    .measurement { display: grid; grid-template-columns: 1fr; text-align: right; gap: .55rem; font-size: .85rem; }
    .measurement span { grid-row: 1; }
    .track div { height: 5px; }
    :is(td, th):nth-child(2) { width: 35%; }
  }
  @media (max-width: 600px) {
    .choice, .buttons { width: 100%; }
    .choice { gap: .6rem; }
    button { flex: auto; padding: .5rem .25rem; font-size: .82rem; }
    .options { gap: .7rem; }
    table { table-layout: fixed; font-size: .82rem; hyphens: auto; overflow-wrap: anywhere; }
    th:first-child { width: 29%; }
    thead th { font-size: .72rem; }
    .measurement { font-size: .77rem; }
    .measurement span { min-width: 0; }
    :is(td, th):nth-child(2) { width: 28%; }
  }
</style>
