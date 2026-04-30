<script lang="ts">
	let {
		value,
		busy = false,
		error = null,
		onChange
	}: {
		value: string;
		busy?: boolean;
		error?: string | null;
		onChange: (value: string) => void;
	} = $props();
</script>

<section class="hero-panel">
	<div class="hero-copy">
		<p class="eyebrow">How Is This Related to e?</p>
		<h1>The surreal number oracle for Euler’s favorite constant.</h1>
		<p class="intro">
			Type any positive number and the oracle will explain why it was secretly orbiting
			around <span>e</span> the whole time.
		</p>
	</div>

	<label class="number-console">
		<span class="console-label">Offer a number</span>
		<input
			type="number"
			inputmode="decimal"
			min="0.0000001"
			step="any"
			value={value}
			oninput={(event) => onChange((event.currentTarget as HTMLInputElement).value)}
			placeholder="137"
			aria-describedby="number-help"
		/>
		<div class="console-meta" id="number-help">
			<span>{busy ? 'consulting the engine...' : 'positive reals only'}</span>
			{#if error}
				<span class="input-error">{error}</span>
			{/if}
		</div>
	</label>
</section>
