const schemaExample = `enum Fruit { apple, pear }
enum Size { small, big }

type Money = Decimal @currency(code = USD)

checkout(
  count: Number,
  fruit: Fruit,
  size: Size,
  total: Money
)`;

const localeExample = `impl Fruit {
  apple {
    form nom(Plural) {
      one => apple
      _ => apples
    }
  }

  pear {
    form nom(Plural) {
      one => pear
      _ => pears
    }
  }
}

form SizeWord(Size) {
  small => compact
  big => full-size
}

checkout = {count} {SizeWord(size)} {fruit.nom(count)}, {total}`;

const checkout = 'main.checkout({\n    count: 3, fruit: "apple",\n    size: "big", total: 1234\n  })';
const nextLocale = "locale === 'en' ? 'fr' : 'en'";
const react = `import { useLinguini } from './i18n';

export function Cart() {
  const { l, locale, setLocale } = useLinguini();
  const total = l.${checkout};

  return (
    <button onClick={() => setLocale(
      ${nextLocale}
    )}>
      {total}
    </button>
  );
}`;

function vue(nuxt = false) {
  return `<script setup lang="ts">
${nuxt ? '' : "  import { useLinguini } from './i18n';\n"}  const current = useLinguini();
</script>

<template>
  <button @click="current.setLocale(
    current.locale === 'en' ? 'fr' : 'en'
  )">
    {{ current.l.${checkout.replaceAll('\n', '\n    ')} }}
  </button>
</template>`;
}

function svelte(kit = false) {
  const prefix = kit ? '' : 'current.';
  return `<script lang="ts">
  ${kit ? "import { l, locales, setLocale } from '$linguini';"
    : "import { useLinguini } from './i18n';\n  const current = useLinguini();"}
</script>

<p>{${prefix}l.${checkout}}</p>
${kit ? `{#each locales as locale (locale)}
  <button onclick={() => setLocale(locale)}>
    {locale}
  </button>
{/each}` : `<button onclick={() => current.setLocale(
  current.locale === 'en' ? 'fr' : 'en'
)}>
  {current.locale}
</button>`}`;
}

const solid = `import { useLinguini } from './i18n';

export function Cart() {
  const current = useLinguini();
  const total = () => current().l.${checkout};

  return (
    <button onClick={() => current().setLocale(
      current().locale === 'en' ? 'fr' : 'en'
    )}>
      {total()}
    </button>
  );
}`;

/** @type {Record<string, { source: string, language: string }>} */
export const examples = {
  schema: { source: schemaExample, language: 'linguini-schema' },
  locale: { source: localeExample, language: 'linguini-locale' }
};

for (const language of ['js', 'ts']) {
  const jsx = language + 'x';
  const consumers = {
    svelte: { source: svelte(), language: 'svelte' },
    sveltekit: { source: svelte(true), language: 'svelte' },
    react: { source: react, language: jsx },
    nextjs: { source: "'use client';\n\n" + react, language: jsx },
    vue: { source: vue(), language: 'vue' },
    nuxt: { source: vue(true), language: 'vue' },
    solid: { source: solid, language: jsx },
    tanstack: { source: react, language: jsx }
  };
  for (const [id, example] of Object.entries(consumers)) {
    if (language === 'js') example.source = example.source.replace(' lang="ts"', '');
    examples[id + '-' + language] = example;
  }
}
