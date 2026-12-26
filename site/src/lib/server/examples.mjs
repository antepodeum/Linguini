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

const sveltekitExample = `<script lang="ts">
  import { l, setLocale } from '$linguini';
  import { locales } from '$linguini/locale';
</script>

<p>
  {l.main.checkout({
    count: 3,
    fruit: "apple",
    size: "big",
    total: 1234
  })}
</p>

{#each locales as locale (locale)}
  <button
    type="button"
    onclick={() => setLocale(locale)}
  >
    {locale}
  </button>
{/each}`;

export const examples = {
  schema: { source: schemaExample, language: 'linguini-schema' },
  locale: { source: localeExample, language: 'linguini-locale' },
  sveltekit: { source: sveltekitExample, language: 'svelte' }
};
