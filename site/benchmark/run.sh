#!/usr/bin/env bash
# Keep the benchmark toolchain and Bloom's checked-in example results out of site builds.
set -euo pipefail
cd "$(dirname "$0")"
revision=3e4a14302e6d8e2ee625326b9c4b989d11bea07a
export BLOOM
BLOOM=$(mktemp -d)
trap 'rm -rf -- "$BLOOM"' EXIT
export PLAYWRIGHT_BROWSERS_PATH="$BLOOM/browsers"
if [[ $(bun --version 2>/dev/null || true) != 1.4.5 ]]; then
  npm install --prefix "$BLOOM/tools" --no-fund --no-audit bun@1.4.5
  export PATH="$BLOOM/tools/node_modules/.bin:$PATH"
fi
[[ $(bun --version) == 1.4.5 ]]
git -C "$BLOOM" init --quiet
git -C "$BLOOM" remote add origin https://github.com/intlayer-org/benchmark-i18n.git
git -C "$BLOOM" fetch -q --depth 1 --filter=blob:none origin "$revision"
git -C "$BLOOM" sparse-checkout init --cone
git -C "$BLOOM" sparse-checkout set apps-benchmark/vite-svelte-{base-app,static,dynamic} test-utils report/scripts
git -C "$BLOOM" checkout --quiet --detach "$revision"
(
  cd "$BLOOM"
  bun install --frozen-lockfile --filter 'vite-svelte-*' --filter test-utils
  apps-benchmark/vite-svelte-base-app/node_modules/.bin/playwright install --only-shell chromium
)
node prepare.mjs
bash measure.sh vite-svelte-base-app \
  vite-svelte-static/{svelte-intlayer,linguini,svelte-i18n,paraglide-js,tolgee,wuchale,intlayer-compat-svelte-i18n}-app \
  vite-svelte-dynamic/{linguini,svelte-intlayer,svelte-i18n,tolgee}-app
(
  cd "$BLOOM"
  bun report/scripts/summarize.ts --framework vite-svelte --out "$BLOOM/bloom"
)
node report.mjs
if [[ -n ${BLOOM_OUTPUT:-} ]]; then
  mkdir "$BLOOM_OUTPUT"
  cp "$BLOOM"/bloom-vite_svelte-*.json "$BLOOM_OUTPUT/"
  cp -R "$BLOOM/results" "$BLOOM_OUTPUT/"
fi
