<script lang="ts">
	import katex from 'katex';

	let {
		latex,
		display = false,
		className = ''
	}: {
		latex: string;
		display?: boolean;
		className?: string;
	} = $props();

	const rendered = $derived.by(() =>
		katex.renderToString(latex, {
			displayMode: display,
			throwOnError: false,
			strict: 'ignore',
			output: 'html'
		})
	);
</script>

<span class={`math-text ${display ? 'display' : 'inline'} ${className}`.trim()}>{@html rendered}</span>
