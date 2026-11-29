<script lang="ts">
  import {onMount} from 'svelte';
  import {setLocale} from '$lib/generated/linguini/svelte';
  let ready=$state(false);
  let result=$state('');
  onMount(()=>{ready=true;});
  async function showOne() {
    const {one}=await import('$lib/variant-copy');
    result=one();
  }
  async function showTwo() {
    const {two}=await import('$lib/variant-copy');
    result=two();
  }
  async function showBoth() {
    const {both}=await import('$lib/variant-copy');
    result=both();
  }
</script>

<button disabled={!ready} onclick={showOne}>One</button>
<button disabled={!ready} onclick={showTwo}>Two</button>
<button disabled={!ready} onclick={showBoth}>Both</button>
<button disabled={!ready} onclick={()=>setLocale('fr')}>French</button>
<output data-variant>{result}</output>
