<script lang="ts">
	import '../styles/app.css';
	import type { LayoutProps } from './$types';

	let { children, data }: LayoutProps = $props();

	$effect(() => {
		const attrs = data.linguini?.htmlAttrs;
		if (!attrs) return;
		document.documentElement.lang = attrs.lang;
		document.documentElement.dir = attrs.dir;
	});
</script>

{@render children()}
