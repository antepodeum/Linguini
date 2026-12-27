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

const consumer = `import { createPageCatalog } from
  '@antepodeum/linguini-web/catalog';
import main from './generated/catalogs/main.js';
import type { Locale } from './generated/locale.js';

const catalog = createPageCatalog(main);

export async function cart(locale: Locale) {
  const l = await catalog.prepareLinguini(locale);
  return l.main.checkout({
    count: 3,
    fruit: "apple",
    size: "big",
    total: 1234
  });
}`;

export const examples = {
  schema: { source: schemaExample, language: 'linguini-schema' },
  locale: { source: localeExample, language: 'linguini-locale' },
  consumer: { source: consumer, language: 'typescript' }
};
