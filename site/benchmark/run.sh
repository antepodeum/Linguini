#!/usr/bin/env bash
# Keep the benchmark toolchain and Bloom's checked-in example results out of site builds.
set -euo pipefail
cd "$(dirname "$0")"
host=${1:-svelte}
case "$host" in
  sveltekit) framework=vite-svelte ;;
  nuxt) framework=vite-vue ;;
  *) framework=$(node --input-type=module -e '
  import { hosts } from "./hosts.mjs";
  const host = process.argv[1];
  if (!Object.hasOwn(hosts, host)) {
    console.error("Choose " + [...Object.keys(hosts), "sveltekit", "nuxt"].join(", "));
    process.exit(1);
  }
  console.log(hosts[host][0]);' -- "$host") ;;
esac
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
git -C "$BLOOM" sparse-checkout set apps-benchmark test-utils report/scripts
git -C "$BLOOM" checkout --quiet --detach "$revision"
(
  cd "$BLOOM"
  bun install --frozen-lockfile --filter 'vite-*' --filter 'nextjs-*' --filter 'tanstack-*' --filter test-utils
  "apps-benchmark/$framework-base-app/node_modules/.bin/playwright" install --only-shell chromium
)
compare() {
  node component-probe.mjs
  node align-content.mjs "$host"
  if [[ $host == svelte || $host == svelte-page ]]; then
    node prepare.mjs "$host"
  elif [[ $host == react-page ]]; then
    node prepare-host.mjs react-page
  else
    node prepare-host.mjs "$framework"
  fi
  if [[ $framework == vite-* ]]; then
    node check-locales.mjs "$host" --record
  fi
  node --input-type=module -e '
  import { applications } from "./hosts.mjs";
  for (const app of applications(process.argv[1])) console.log(app.path, app.name);
' "$host" > "$BLOOM/queue"
  while read -r app name; do
    if ! bash measure.sh "$app"; then
      if [[ $app == *-base-app || $app == */linguini-app ]]; then exit 1; fi
      echo "$name unavailable" >&2
      mkdir -p "$BLOOM/results/$name"
      touch "$BLOOM/results/$name/run-failed"
    fi
  done < "$BLOOM/queue"
}
if [[ $host == sveltekit || $host == nuxt ]]; then
  node "ssr/${host/sveltekit/kit}.mjs"
  bash measure.sh "$host-base-app" "$host-linguini"
  node ssr/report.mjs "$host" > "$BLOOM/$host.json"
else
  compare
  if [[ $host == nextjs || $host == tanstack ]]; then
    node ssr/check-documents.mjs "$host"
  else
    node check-locales.mjs "$host"
  fi
  node report.mjs "$host" > "$BLOOM/$host.json"
fi
cat "$BLOOM/$host.json"
if [[ -n ${BLOOM_OUTPUT:-} ]]; then
  mkdir "$BLOOM_OUTPUT"
  cp "$BLOOM/$host.json" "$BLOOM_OUTPUT/"
  cp -R "$BLOOM/results" "$BLOOM/paired-baselines" "$BLOOM_OUTPUT/"
fi
