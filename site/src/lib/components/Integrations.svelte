<script lang="ts">
  import { ArrowUpRight } from '@lucide/svelte';
  import { l } from '$linguini';
  import { frameworks } from '$lib/benchmarks/libraries';
  import { integrations, filename } from '$lib/integrations';
  import CodeBlock from './code-block.svelte';
  import ExampleLanguage from './ExampleLanguage.svelte';
  import FrameworkPicker from './FrameworkPicker.svelte';

  let { repo, introduction, blocks, file = $bindable(), selected = $bindable(), language = $bindable() }: {
    repo: string;
    introduction: string;
    blocks: Record<string, string>;
    file: string;
    selected: string;
    language: string;
  } = $props();

  const integration = $derived(integrations[selected]);
  const files = $derived({ schema: 'main.lgs', locale: 'en.lgl', consumer: filename(selected, language) });
  const block = $derived(file === 'consumer' ? selected + '-' + language : file);
  const guide = $derived(selected === 'sveltekit'
    ? 'docs/web-sveltekit.md' : 'packages/' + integration.adapter + '/README.md');
</script>

<section id="web">
  <h2>{l.main.web.kicker}</h2>
  <div class="picker">
    <ExampleLanguage bind:language />
    <FrameworkPicker {selected} select={id => { selected = id; file = 'consumer'; }} />
  </div>
  <div class="split" id="codegen">
    <div>
      <div class="caption">{l.main.site.how}</div>
      <h3>{l.main.web.title}</h3>
      <p>{introduction}</p>
      <p>{l.main.codegen.ts_desc}</p>
      {#key selected}
        <div class="binding reveal">
          <code>@antepodeum/linguini-{integration.adapter}{integration.entry ?? ''}</code>
          <code>{integration.setup}()</code>
        </div>
      {/key}
      <a class="guide" href={repo + '/blob/dev/' + guide}>
        {l.main.hero.primary_cta} · {frameworks[selected]} <ArrowUpRight size={17} />
      </a>
    </div>
    <div class="editor">
      <div class="switches">
        {#each Object.entries(files) as [key, name] (key)}
          <button aria-pressed={file === key} onclick={() => file = key}>{name}</button>
        {/each}
      </div>
      {#key block}
        <CodeBlock html={blocks[block]} class="reveal" />
      {/key}
    </div>
  </div>
</section>

<style>
  section { border-top: 1px solid var(--line); padding-top: clamp(60px, 7vw, 100px); }
  .picker { display: flex; gap: 1.25rem; align-items: center; }
  .picker :global(.hosts) { flex: 1; }
  .picker :global(.hosts button) { flex: auto; }
  .picker :global(.languages button) { height: 42px; }
  h2 { margin-top: 0; }
  h3 { font: 480 clamp(2.1rem, 3.2vw, 3.15rem)/1.08 var(--serif); margin: .85rem 0; text-wrap: balance; }
  p + p { margin-top: .75rem; }
  .split { border: 0; padding-top: 2rem; }
  .binding { margin-block: 1.4rem .5rem; display: grid; gap: .3rem; font: .9rem/1.5 var(--mono); overflow-wrap: anywhere; }
  .binding code + code { color: #b6dca5; }
  @media (max-width: 1150px) {
    .picker { flex-direction: column; align-items: start; gap: .75rem; }
  }
  @media (max-width: 900px) {
    .split { padding-top: 1rem; }
    .editor { grid-row: 1; }
  }
  @media (max-width: 470px) {
    .binding { min-height: calc(3lh + .3rem); align-content: end; }
    .guide { font-size: .9rem; }
  }
</style>
