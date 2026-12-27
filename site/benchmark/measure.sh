#!/usr/bin/env bash
set -euo pipefail
cd "${BLOOM:?}"
export ITERATIONS=15 CI=true NEXT_TELEMETRY_DISABLED=1 NUXT_TELEMETRY_DISABLED=1
unset BASELINE_RESULTS_DIR

timing() {
  bun run test:reactivity && bun run test:rendering
}

# Bloom writes the base probes under the package name even when its directory
# has a different name. Restore the standalone baseline on every exit path.
pair_baseline() (
  local saved
  saved=$(mktemp -d "$BLOOM/base.XXXXXX")
  mv "results/$base_name" "$saved/original"
  trap 'if [[ -d results/$base_name ]]; then mv "results/$base_name" "$saved/timing"; fi
        mv "$saved/original" "results/$base_name"' EXIT
  (unset BASELINE_RESULTS_DIR; cd "apps-benchmark/$base" && bun run build && timing)
  mkdir -p "$BLOOM/paired-baselines"
  mv "results/$base_name" "$BASELINE_RESULTS_DIR"
)

for app in "$@"; do
  dir="$PWD/apps-benchmark/$app"
  name=$(cd "$dir" && node -p "require('./package.json').name")
  echo "Measuring $name"
  if [[ -e results/$name || -e paired-baselines/$name ]]; then
    echo "Refusing to mix existing measurements for $name" >&2
    exit 1
  fi
  (cd "$dir" && bun run build)
  if [[ $app != *-base-app ]]; then
    category=${app%%/*}
    host=${category%-*}
    base=${host%-scoped}-base-app
    base_name=$(cd "apps-benchmark/$base" && node -p "require('./package.json').name")
    export BASELINE_RESULTS_DIR="$BLOOM/paired-baselines/$name"
    pair_baseline
  fi
  (cd "$dir" && timing)
  unset BASELINE_RESULTS_DIR
  (
    cd "$dir"
    bun run test:pages
    if [[ $app == sveltekit-* || $app == nuxt-* ]]; then
      bun run test:ssr
    else
      log=$(mktemp "$BLOOM/components.XXXXXX")
      bun run test:components 2>&1 | tee "$log"
      if grep -Eq 'Failed to build |✗ ' "$log" || [[ ! -s $BLOOM/results/$name/components-size.json ]]; then
        echo "$name has incomplete component measurements" >&2
        touch "$BLOOM/results/$name/components-failed"
        [[ $name != *linguini* ]] || exit 1
      fi
      if node -e "process.exit(require('./package.json').scripts['test:lib-size'] ? 0 : 1)"; then
        bun run test:lib-size
        if [[ ! -s $BLOOM/results/$name/empty-component-size.json ]]; then
          echo "$name has no library measurement" >&2
          touch "$BLOOM/results/$name/library-failed"
          [[ $name != *linguini* ]] || exit 1
        fi
      fi
    fi
    if ! bun run test:content; then
      echo "$name failed Bloom content validation" >&2
      touch "$BLOOM/results/$name/content-failed"
      [[ $name != *linguini* && $name != *-base-app ]] || exit 1
    fi
  )
done
