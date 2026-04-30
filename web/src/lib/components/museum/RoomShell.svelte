<script lang="ts">
	let {
		kicker,
		title,
		subtitle,
		accent = '',
		children
	}: {
		kicker: string;
		title: string;
		subtitle: string;
		accent?: string;
		children?: import('svelte').Snippet;
	} = $props();
</script>

<section class={`room-shell ${accent}`}>
	<header class="room-header page-shell">
		<p class="eyebrow">{kicker}</p>
		<h1>{title}</h1>
		<p class="room-subtitle">{subtitle}</p>
	</header>

	{@render children?.()}
</section>
