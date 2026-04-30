<script lang="ts">
	let {
		checked,
		onToggle
	}: {
		checked: boolean;
		onToggle: (value: boolean) => void;
	} = $props();
</script>

<label class="explain-toggle">
	<span>show the actual math</span>
	<button
		type="button"
		class:checked
		aria-pressed={checked}
		aria-label="Toggle mathematical explanations"
		onclick={() => onToggle(!checked)}
	>
		<span class="thumb"></span>
	</button>
</label>
