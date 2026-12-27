<script lang="ts">
  import { ArrowUpRight } from '@lucide/svelte';
  import { l } from '$linguini';
  import { frameworks } from '$lib/benchmarks/libraries';
  import { integrations } from '$lib/integrations';
  import FrameworkPicker from './FrameworkPicker.svelte';

  let { repo }: { repo: string } = $props();
  let selected = $state('react');
  const integration = $derived(integrations[selected]);
  const guide = $derived(selected === 'sveltekit'
    ? 'docs/web-sveltekit.md' : 'packages/' + integration.adapter + '/README.md');
</script>

<section id="web">
  <div class="heading">
    <h2>{l.main.web.kicker}</h2>
    <FrameworkPicker {selected} select={id => selected = id} />
  </div>
  <div class="split">
    <div>
      <div class="caption">{frameworks[selected]}</div>
      <h3>{l.main.web.title}</h3>
      <p>{l.main.web.intro}</p>
      <div class="binding">
        <code>@antepodeum/linguini-{integration.adapter}{integration.entry ?? ''}</code>
        <code>{integration.setup}()</code>
      </div>
      <a class="guide" href={repo + '/blob/dev/' + guide}>
        {l.main.hero.primary_cta} · {frameworks[selected]} <ArrowUpRight size={17} />
      </a>
    </div>
    <div class="editor">
      <div class="file">{integration.file}</div>
      <pre><code>{integration.source}</code></pre>
    </div>
  </div>
</section>

<style>
  section { border-top: 1px solid var(--line); padding-top: clamp(60px, 7vw, 100px); }
  .heading { display: flex; flex-wrap: wrap; align-items: center; gap: 1.5rem; justify-content: space-between; }
  h2 { margin: 0; }
  h3 { font: 480 clamp(2.1rem, 3.2vw, 3.15rem)/1.08 var(--serif); margin: .85rem 0; text-wrap: balance; }
  .split { border: 0; padding-top: 2rem; }
  .binding { margin-block: 1.4rem .5rem; display: grid; gap: .3rem; font: .9rem/1.5 var(--mono); overflow-wrap: anywhere; }
  .binding code + code { color: #b6dca5; }
  .file { border-bottom: 1px solid var(--line); }
  pre { margin: 0; padding: 1.35rem; min-height: 22rem; white-space: pre-wrap; overflow-wrap: anywhere; font: .86rem/1.6 var(--mono); }
  @media (max-width: 630px) {
    pre { padding: .9rem; font-size: .78rem; min-height: auto; }
  }
</style>
