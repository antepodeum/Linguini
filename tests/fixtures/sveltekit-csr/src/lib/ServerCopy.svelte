<script lang="ts">
  import {l} from '$lib/generated/linguini/svelte';
  const keys = ['label'] as const;
</script>

<h1>{l.main.title}</h1>
<p data-greet>{l.main.greet({name:'Ada'})}</p>
<p data-count>{l.main.count('apple',2)}</p>
<p data-direct>{l.main.direct({item:'apple',value:2})}</p>
<p data-inline>{l.main.inline(2)}</p>
<p data-stamp>{l.main.stamp('2024-01-02')}</p>
{#each keys as key (key)}<p data-nested>{l.main.nested[key]}</p>{/each}
<p data-style-percent>{l.main.percent({value:0.125})}</p>
<p data-style-scientific>{l.main.scientific(1234.5)}</p>
<p data-style-engineering>{l.main.engineering('12345.678')}</p>
<p data-currency-code>{l.main.currency_code({value:'1.005'})}</p>
<p data-currency-name>{l.main.currency_name({value:'1.005'})}|{l.main.currency_name('2.5')}</p>
<p data-compact-amount>{l.main.compact_amount('999.5')}|{l.main.compact_amount({value:'1250'})}</p>
<p data-compact-currency>{l.main.compact_currency('999.5')}|{l.main.compact_currency({value:'-1250'})}</p>
<p data-preferred-time>{l.main.preferred_time('2024-01-02T18:30:00Z')}</p>
<p data-narrow-currency>{l.main.narrow_currency('1234.5')}</p>
<p data-standard-currency>{l.main.standard_currency('1234.5')}</p>
<p data-precise-stamp>{l.main.precise_stamp('2024-01-01T00:00:00.123Z')}</p>
<p data-fallback-stamp>{l.main.fallback_stamp({value:'2024-01-01T00:00:00.123Z'})}</p>
<p data-buddhist-stamp>{l.main.buddhist_stamp('2024-01-01')}</p>
<p data-indian-before>{l.main.indian_stamp('2024-03-20')}</p>
<p data-indian-stamp>{l.main.indian_stamp({value:'2024-03-21'})}</p>
<p data-roc-stamp>{l.main.roc_stamp('1911-12-31T23:00:00-01:00')}</p>
<p data-japanese-before>{l.main.japanese_stamp('2019-04-30')}</p>
<p data-japanese-stamp>{l.main.japanese_stamp('2019-04-30T23:00:00-01:00')}</p>
<p data-cash-currency>{l.main.cash_currency({value:'1.25'})}</p>
<p data-iso-stamp>{l.main.iso_stamp('2021-01-01')}</p>
<p data-offset-stamp>{l.main.offset_stamp('2023-12-31T23:45:56.123Z')}</p>
<p data-style-permille>{l.main.permille('0.125')}</p>
<p data-local-weekday>{l.main.local_weekday('2024-01-01')}</p>
