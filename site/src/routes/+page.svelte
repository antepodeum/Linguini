<script lang="ts">
  import { base } from '$app/paths';
  import { ArrowRight, ArrowUpRight, ChevronDown, Minus, Plus } from '@lucide/svelte';
  import { codegenIntroduction } from '$lib/chunk-lab-copy.js';
  import Benchmark from '$lib/components/Benchmark.svelte';
  import Button from '$lib/components/button.svelte';
  import CodeBlock from '$lib/components/code-block.svelte';
  import FruitIcon from '$lib/components/Fruit.svelte';
  import LocaleMenu from '$lib/components/LocaleMenu.svelte';
  import { linguini } from '$lib/linguini';
  import { l } from '$linguini';
  import type { Fruit, Size } from '$linguini/locales/en';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();

  const repo = 'https://github.com/antepodeum/Linguini';
  const docs = repo + '/blob/dev/docs/';
  const files = { schema: 'main.lgs', locale: 'en.lgl', sveltekit: '+page.svelte' };
  let file = $state<keyof typeof files>('schema');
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
    <img src="{base}/icons/favicon.svg" alt="" width="40" height="40" />
    {l.main.hero.title}
  </a>
{/snippet}

<header id="top" class="frame">
  {@render brand()}
  <nav>
    <a href="#codegen">{l.main.site.how}</a>
    <a href="#benchmarks">{l.main.site.benchmarks}</a>
    <a href="#web">SvelteKit</a>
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
      <h1>{l.main.hero.tagline}</h1>
      <p>{l.main.hero.copy}</p>
      <div class="actions">
        <Button href={docs + 'getting-started.md'}>{l.main.hero.primary_cta} <ArrowRight size={17}/></Button>
        <a href="#playground">{l.main.playground.kicker} <ChevronDown size={16}/></a>
      </div>
    </div>

    <div class="editor">
      <div class="file">
        <span><b>TS</b> cart.ts</span>
        <span class="live">{l.main.playground.kicker}</span>
      </div>
      <code class="call"><span>import</span> {'{ l }'} <span>from</span> <em>'$linguini'</em>;<br/>
        l.main.playground.<strong>cart_summary</strong>(<i>{count}</i>, <em>'{fruit}'</em>);</code>

      <div class="preview">
        <div class="result">
          <div class="fruit"><FruitIcon {fruit}/></div>
          <div>
            <span class="caption">{l.main.site.output} · {linguini.locale}</span>
            <output aria-live="polite">{l.main.playground.cart_summary(count, fruit)}</output>
          </div>
        </div>
        <div class="controls">
          <div>
            <label for="quantity">{l.main.playground.count_label}</label>
            <div class="stepper">
              <button aria-label={'−1 ' + l.main.playground.count_label} disabled={!count} onclick={() => quantity = count - 1}><Minus size={16}/></button>
              <input id="quantity" type="number" min="0" max="999" bind:value={quantity} onblur={() => quantity = count} />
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
        </div>
      </div>
    </div>
  </section>

  <Benchmark report={data.benchmark} method={repo + '/blob/dev/site/README.md#translation-benchmark'} />

  <section id="codegen" class="split">
    <div>
      <div class="caption">{l.main.site.how}</div>
      <h2>{l.main.codegen.title}</h2>
      <p>{codegenIntroduction()}</p>
      <h3>{l.main.codegen.ts_title}</h3>
      <p>{l.main.codegen.ts_desc}</p>
      <h3>{l.main.codegen.svelte_title}</h3>
      <p>{l.main.codegen.svelte_desc}</p>
      <h3>{l.main.codegen.planned_title}</h3>
      <p>Rust · Kotlin · Swift · Go · Python · C#</p>
    </div>
    <div class="editor">
      <div class="switches">
        {#each Object.entries(files) as [key, name] (key)}
          <button aria-pressed={file === key} onclick={() => file = key as keyof typeof files}>{name}</button>
        {/each}
      </div>
      <CodeBlock html={data.codeBlocks[file]} />
    </div>
  </section>

  <section id="playground" class="split">
    <div>
      <div class="caption">{l.main.playground.kicker}</div>
      <h2>{l.main.site.one_call}</h2>
      <p>{l.main.site.adjust}</p>
      <div class="fields">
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
        <p>{l.main.playground.sentence({ fruit, size, count, amount, date })}</p>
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

  <section id="web" class="split">
    <div>
      <div class="caption">{l.main.web.kicker}</div>
      <h2>{l.main.web.title}</h2>
      <a class="guide" href={docs + 'web-sveltekit.md'}>{l.main.hero.primary_cta} <ArrowUpRight size={17}/></a>
    </div>
    <div>
      <p>{l.main.web.intro}</p>
      <ul>
        <li>{l.main.web.routing}</li>
        <li>{l.main.web.cookie}</li>
        <li>{l.main.web.fallback}</li>
        <li>{l.main.web.reactivity}</li>
        <li>{l.main.web.links}</li>
      </ul>
      <div class="metadata">
        <span>{l.main.playground.localized_path_label} <code>{linguini.localizeHref('/')}</code></span>
        <span>{l.main.playground.cookie_label} <code>LINGUINI_SITE_LOCALE={linguini.locale}</code></span>
      </div>
    </div>
  </section>
</main>

<footer class="frame">
  {@render brand()}
  <a href="https://marketplace.visualstudio.com/items?itemName=antepod.linguini-vscode">VS Code <ArrowUpRight size={15}/></a>
  <a href="https://open-vsx.org/extension/antepod/linguini-vscode">Open VSX <ArrowUpRight size={15}/></a>
  <a href={repo}>GitHub <ArrowUpRight size={15}/></a>
</footer>
