<script lang="ts">
  import { base } from '$app/paths';
  import { ArrowRight, ArrowUpRight, ChevronDown, Minus, Plus } from '@lucide/svelte';
  import { codegenIntroduction } from '$lib/chunk-lab-copy.js';
  import Integrations from '$lib/components/Integrations.svelte';
  import Benchmark from '$lib/components/Benchmark.svelte';
  import Button from '$lib/components/button.svelte';
  import ExampleLanguage from '$lib/components/ExampleLanguage.svelte';
  import { frameworks } from '$lib/benchmarks/libraries';
  import { filename } from '$lib/integrations';
  import FruitIcon from '$lib/components/Fruit.svelte';
  import LocaleMenu from '$lib/components/LocaleMenu.svelte';
  import { linguini } from '$lib/linguini';
  import { l } from '$linguini';
  import type { Fruit, Size } from '$linguini/locales/en';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();

  const repo = 'https://github.com/antepodeum/Linguini';
  const docs = repo + '/blob/dev/docs/';
  let language = $state('ts');
  let selected = $state('svelte');
  let file = $state('consumer');
  const vue = $derived(selected === 'vue' || selected === 'nuxt');
  const svelte = $derived(selected === 'svelte' || selected === 'sveltekit');
  const prefix = $derived(selected === 'solid' ? 'current().' : vue || selected === 'svelte' ? 'current.' : '');
  let quantity = $state<number | undefined>(3);
  let count = $derived(Math.trunc(Math.max(0, Math.min(999, quantity ?? 0))));
  let fruit = $state<Fruit>('apple');
  let size = $state<Size>('small');
  let price = $state<number | undefined>(1299.5);
  let amount = $derived(price ?? 0);
  let date = $state('2026-05-19');

</script>

<svelte:head>
  <title>{l.main.hero.title} | typed localization language</title>
  <meta name="description" content={l.main.hero.copy} />
</svelte:head>

{#snippet brand()}
  <a href="#top" class="brand">
    <img src="{base}/icons/favicon.svg?v=2" alt="" width="40" height="40" />
    {l.main.hero.title}
  </a>
{/snippet}

{#snippet fruitControls(id: string)}
  <div>
    <label for={id}>{l.main.playground.count_label}</label>
    <div class="stepper">
      <button aria-label={'−1 ' + l.main.playground.count_label} disabled={!count} onclick={() => quantity = count - 1}><Minus size={16}/></button>
      <input id={id} type="number" min="0" max="999" bind:value={quantity} onblur={() => quantity = count} />
      <button aria-label={'+1 ' + l.main.playground.count_label} disabled={count >= 999} onclick={() => quantity = count + 1}><Plus size={16}/></button>
    </div>
  </div>
  <label>{l.main.playground.fruit_label}
    <select bind:value={fruit}>
      <option value="apple">{l.main.playground.fruit_apple_label}</option>
      <option value="pear">{l.main.playground.fruit_pear_label}</option>
      <option value="orange">{l.main.playground.fruit_orange_label}</option>
    </select>
  </label>
{/snippet}

<header id="top" class="frame">
  {@render brand()}
  <nav>
    <a href="#codegen">{l.main.site.how}</a>
    <a href="#benchmarks">{l.main.site.benchmarks}</a>
    <a href="#web">{l.main.web.kicker}</a>
  </nav>
  <div class="tools">
    <a href={repo}>GitHub <ArrowUpRight size={16}/></a>
    <LocaleMenu label={l.main.site.switch_language}/>
  </div>
</header>

<main class="frame">
  <section class="hero">
    <div class="pitch">
      <img src="{base}/fork.svg" class="fork" width="216" height="78" alt="" />
      <h1 id="demo-heading">{l.main.hero.tagline}</h1>
      <p>{l.main.hero.copy}</p>
      <div class="actions">
        <Button href={docs + 'getting-started.md'}>{l.main.hero.primary_cta} <ArrowRight size={17}/></Button>
        <a href="#playground">{l.main.playground.kicker} <ChevronDown size={16}/></a>
      </div>
    </div>

    <div class="editor">
      <div class="file">
        <ExampleLanguage bind:language />
        <select aria-label={l.main.comparison.framework} bind:value={selected}>
          {#each Object.entries(frameworks) as [id, label] (id)}
            <option value={id}>{label}</option>
          {/each}
        </select>
        <a href="#web" onclick={() => file = 'consumer'}>{filename(selected, language)}</a>
      </div>
      {#key selected}
        <code class="call reveal">
          {#if selected === 'sveltekit'}
            <span>import</span> {'{ l }'} <span>from</span> <em>'$linguini'</em>;
          {:else}
            <span>const</span> {prefix ? 'current' : '{ l }'} = <strong>useLinguini</strong>();
          {/if}
          <br/>{vue ? '{{ ' : svelte ? '{' : selected === 'solid' ? '() => ' : 'return '}{prefix}l.main.playground.<strong>cart_summary</strong>(<b><i>{count}</i>, <em>'{fruit}'</em></b>){vue ? ' }}' : svelte ? '}' : ';'}
        </code>
      {/key}

      <div class="preview">
        <div class="result">
          {#key fruit}<div class="fruit reveal"><FruitIcon {fruit}/></div>{/key}
          <div>
            <span class="caption live">{l.main.site.output} · {linguini.locale}</span>
            <output aria-live="polite">
              {#key fruit + linguini.locale}<span class="reveal">{l.main.playground.cart_summary(count, fruit)}</span>{/key}
            </output>
          </div>
        </div>
        <div class="controls" role="group" aria-labelledby="demo-heading">
          {@render fruitControls('quantity')}
        </div>
      </div>
    </div>
  </section>

  <Benchmark report={data.benchmark} method={repo + '/blob/dev/site/benchmark/README.md'} />

  <Integrations {repo} introduction={codegenIntroduction()} blocks={data.codeBlocks} bind:language bind:selected bind:file />

  <section id="playground" class="split">
    <div>
      <div class="caption">{l.main.playground.kicker}</div>
      <h2 id="playground-heading">{l.main.site.one_call}</h2>
      <p>{l.main.site.adjust}</p>
      <div class="fields" role="group" aria-labelledby="playground-heading">
        {@render fruitControls('playground-quantity')}
        <label>{l.main.playground.size_label}
          <select bind:value={size}>
            <option value="small">{l.main.playground.size_small_label}</option>
            <option value="big">{l.main.playground.size_big_label}</option>
          </select>
        </label>
        <label>{l.main.playground.amount_label}<input type="number" step="0.01" bind:value={price}/></label>
        <label>{l.main.playground.date_label}<input type="date" min="0001-01-01" max="9999-12-31" bind:value={date}/></label>
      </div>
    </div>
    <div class="examples" aria-live="polite">
      {#if date}
        {#key fruit + size + linguini.locale}
          <p class="reveal">{l.main.playground.sentence({ fruit, size, count, amount, date })}</p>
        {/key}
      {/if}
      <ul>
        <li>{l.main.playground.size_line(size)}</li>
        <li>{l.main.playground.number_format({ value: amount })}</li>
        <li>{l.main.playground.currency_format(amount)}</li>
        {#if date}
          <li>{l.main.playground.date_format({ date })}</li>
          <li>{l.main.playground.override_format({ date, amount })}</li>
        {/if}
      </ul>
    </div>
  </section>

</main>

<footer class="frame">
  {@render brand()}
  <a href="https://marketplace.visualstudio.com/items?itemName=antepod.linguini-vscode">VS Code <ArrowUpRight size={15}/></a>
  <a href="https://open-vsx.org/extension/antepod/linguini-vscode">Open VSX <ArrowUpRight size={15}/></a>
  <a href={repo}>GitHub <ArrowUpRight size={15}/></a>
</footer>
