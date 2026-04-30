<script lang="ts">
	import favicon from '$lib/assets/favicon.svg';
	import Nav from '$lib/components/museum/Nav.svelte';
	import Shortcuts from '$lib/components/museum/Shortcuts.svelte';
	import 'katex/dist/katex.min.css';
	import '../app.css';

	let { children } = $props();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<meta
		name="description"
		content="An experimental mathematical web app that explains how any positive number is related to Euler's number e."
	/>
</svelte:head>

<Shortcuts />
<Nav />

{@render children()}
