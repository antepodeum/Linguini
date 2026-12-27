import { alignIntlayer } from './content/intlayer.mjs';
import { alignLingui } from './content/lingui.mjs';
import { alignI18next } from './content/i18next.mjs';

const host = process.argv[2];
if (host === 'svelte' || host === 'vue') alignIntlayer(host);
if (host === 'nextjs' || host === 'tanstack') {
  alignLingui(host);
  alignI18next(host);
}
