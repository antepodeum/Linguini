#!/usr/bin/env bash
set -euo pipefail
cd "${BLOOM:?}"
export ITERATIONS=15 CI=true
base=vite-svelte-base-app
timing() {
  bun run test:reactivity || return 1
  bun run test:rendering
}

for app in "$@"; do
  dir="$PWD/apps-benchmark/$app"
  name=$(node -p "require('$dir/package.json').name")
  echo "Measuring $name"
  if [[ -e results/$name ]]; then
    echo "Refusing to mix existing measurements for $name" >&2
    exit 1
  fi
  (cd "$dir" && bun run build)
  if [[ $app != "$base" ]]; then
    # Match the timing workflow. Pair this app with a fresh baseline on this host.
    baseline=$(mktemp -d "$BLOOM/base.XXXXXX")
    mv "results/$base" "$baseline/original"
    (cd "apps-benchmark/$base" && bun run build && timing)
    mv "results/$base" "$baseline/timing"
    mv "$baseline/original" "results/$base"
    export BASELINE_RESULTS_DIR="$baseline/timing"
  fi
  (cd "$dir" && timing) || {
    echo "$name timing incomplete" >&2
    [[ $name != *linguini* && $name != "$base" ]] || exit 1
  }
  unset BASELINE_RESULTS_DIR
  (
    cd "$dir"
    bun run test:pages
    bun run test:components
    if node -e "process.exit(require('./package.json').scripts['test:lib-size'] ? 0 : 1)"; then
      bun run test:lib-size
    fi
    if ! bun run test:content; then
      echo "$name failed Bloom content validation" >&2
      touch "$BLOOM/results/$name/content-failed"
      [[ $name != *linguini* && $name != "$base" ]] || exit 1
    fi
  )
done
