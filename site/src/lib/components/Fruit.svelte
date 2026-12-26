<script lang="ts">
  import type { Fruit } from '$linguini/locales/en';

  let { fruit }: { fruit: Fruit } = $props();
</script>

<svg viewBox="0 0 120 122" fill="none" stroke="#1e1e21" stroke-width="3.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <ellipse cx="60" cy="111" rx="40" ry="5" fill="#080808" stroke="none" opacity=".14" />
  {#if fruit === 'apple'}
    <path d="M56 35C31 21 9 44 14 67c4 22 17 45 32 44 7 0 11-5 18-3 15 7 28-2 38-27 15-37-8-63-35-48-4 3-7 4-11 2Z" fill="#ff5840"/>
    <path d="M61 40Q61 21 50 14M50 40q11 6 22-1" stroke-width="4"/>
    <path d="M61 29Q70 5 96 10Q85 35 61 29Z" fill="#7bad65"/>
    <path d="M26 61q0-12 11-17" stroke="#fff4cc" stroke-width="6"/>
    <path d="M87 87l9-10m-15 20 12-13m-5 11 2-2" stroke-width="2"/>
  {:else if fruit === 'pear'}
    <path d="M65 30Q64 16 75 7" stroke-width="5"/>
    <path d="M66 22Q46 1 27 12Q39 34 66 22Z" fill="#619752"/>
    <path d="M67 25C47 21 45 42 39 52 30 64 12 70 17 90c6 25 46 27 66 18 21-10 26-28 11-47C80 45 85 29 67 25Z" fill="#c2d75a"/>
    <path d="M29 81q0-7 13-16" stroke="#fff4cc" stroke-width="6"/>
    <path d="M72 96l1-1m6-11 1-1m-13 3 1-1m17 5 1-1m-13-14 1-1" stroke-width="3"/>
  {:else}
    <circle cx="60" cy="68" r="44" fill="#ffa72b"/>
    <path d="M61 30Q55 15 44 9" stroke-width="5"/>
    <path d="M59 23Q68 3 99 15Q83 34 59 23Z" fill="#73ad60"/>
    <path d="M29 63q2-14 16-20" stroke="#fff4cc" stroke-width="6"/>
    <path d="M79 78h.5m7 4h.5m-8 9h.5m-9-5h.5m-1 12h.5m21-25h.5" stroke-width="3"/>
  {/if}
  <path d="M47 64v5m20-5v5" stroke-width="5"/>
  <path d="M52 76q5 7 11 0" />
</svg>
