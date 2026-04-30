<script lang="ts">
	import { showExplanation } from '$lib/stores/settings';

	let { title = 'Mathematical note', children }: { title?: string; children?: import('svelte').Snippet } =
		$props();
</script>

{#if $showExplanation}
	<aside class="math-note">
		<p class="explain-label">{title}</p>
		<div class="math-note-body">
			{@render children?.()}
		</div>
	</aside>
{/if}
