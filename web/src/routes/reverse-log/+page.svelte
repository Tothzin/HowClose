<script lang="ts">
	import { onMount } from 'svelte';

	import MathText from '$lib/components/MathText.svelte';
	import MathNote from '$lib/components/museum/MathNote.svelte';
	import NumberInput from '$lib/components/NumberInput.svelte';
	import LogRuler from '$lib/components/reverse/LogRuler.svelte';
	import RoomShell from '$lib/components/museum/RoomShell.svelte';
	import { formatNumber, formatPrecise } from '$lib/format';
	import { inputValue } from '$lib/stores/input';
	import type { ReverseLog } from '$lib/types';
	import { analyzeReverseLog, warmEngine } from '$lib/wasm';

	let payload = $state<ReverseLog | null>(null);
	let loading = $state(true);
	let error = $state<string | null>(null);
	let debounceTimer: ReturnType<typeof setTimeout> | null = null;
	let requestId = 0;

	function handleInput(nextValue: string) {
		inputValue.set(nextValue);
		schedule(nextValue);
	}

	function schedule(raw: string) {
		if (debounceTimer) clearTimeout(debounceTimer);
		debounceTimer = setTimeout(() => {
			void runAnalysis(raw);
		}, 140);
	}

	async function runAnalysis(raw: string) {
		const nextValue = Number(raw);

		if (!raw.trim() || !Number.isFinite(nextValue) || nextValue <= 0) {
			error = 'Enter a finite number greater than zero.';
			loading = false;
			return;
		}

		const activeRequest = ++requestId;
		loading = true;
		error = null;

		try {
			const result = await analyzeReverseLog(nextValue);
			if (activeRequest !== requestId) return;
			payload = result;
		} catch (caught) {
			if (activeRequest !== requestId) return;
			error = caught instanceof Error ? caught.message : String(caught);
		} finally {
			if (activeRequest === requestId) loading = false;
		}
	}

	onMount(() => {
		void warmEngine().then(() => runAnalysis($inputValue));
		return () => {
			if (debounceTimer) clearTimeout(debounceTimer);
		};
	});
</script>

<svelte:head>
	<title>Room 2: Reverse logarithm explorer</title>
</svelte:head>

<RoomShell
	kicker="Room 2"
	title="Reverse logarithm explorer"
	subtitle="Treat a chosen number as a logarithm and ask what kind of impossible scale appears when you exponentiate it."
	accent="room-reverse"
>
	<div class="page-shell room-page">
		<NumberInput value={$inputValue} busy={loading} {error} onChange={handleInput} />

		{#if payload}
			<section class="reverse-shell">
				<div class="reverse-lede">
					<p class="eyebrow">Exact symbolic form</p>
					<h2>
						<MathText
							latex={`e^{${Number.isInteger(payload.input) ? payload.input.toFixed(0) : payload.input.toFixed(3)}}`}
							display={true}
						/>
					</h2>
					<p class="section-copy">
						If your chosen number is really a natural logarithm, then the original quantity
						must be
						<strong>
							<MathText
								latex={`e^{${Number.isInteger(payload.input) ? payload.input.toFixed(0) : payload.input.toFixed(3)}}`}
							/>
						</strong>.
						The result is not just large; it is
						a room-sized argument for scientific notation.
					</p>
				</div>

				<div class="metric-grid">
					<article>
						<p class="metric-label">Scientific notation</p>
						<p class="metric-value">
							<MathText
								latex={`${payload.mantissa.toFixed(3)}\\times 10^{${payload.exponentOfTen}}`}
							/>
						</p>
					</article>
					<article>
						<p class="metric-label">Order of magnitude</p>
						<p class="metric-value"><MathText latex={`10^{${payload.orderOfMagnitude}}`} /></p>
					</article>
					<article>
						<p class="metric-label"><MathText latex={'\\log_{10}(e^n)'} /></p>
						<p class="metric-value">{formatPrecise(payload.log10Value, 5)}</p>
					</article>
				</div>

				<section class="section-card teal reverse-awe">
					<p class="eyebrow">Scale and awe</p>
					<div class="hero-equation">
						<MathText
							latex={`${formatNumber(payload.mantissa, 3)}\\times 10^{${payload.exponentOfTen}}`}
							display={true}
						/>
					</div>
					<p class="section-copy">
						For n = {formatNumber(payload.input, 0)}, this quantity surpasses the number of
						atoms in a human body by roughly
						<MathText latex={`10^{${Math.max(0, payload.orderOfMagnitude - 27)}}`} />.
					</p>
					<LogRuler {payload} />
					<MathNote>
						<p>
							The conversion is exact on a logarithmic scale:
							<MathText latex={'\\log_{10}(e^n)=\\frac{n}{\\ln(10)}'} />. Once you know that
							value, the scientific notation split is just mantissa
							<MathText latex={'=10^{\\text{fractional part}}'} /> and exponent
							<MathText latex={'=\\lfloor \\log_{10}(e^n)\\rfloor'} />.
						</p>
						<p>
							The ruler is drawn in log10-space, which is why cosmic-sized comparisons fit on
							one line instead of exploding off the page.
						</p>
					</MathNote>
				</section>
			</section>
		{:else if !loading}
			<section class="empty-state">
				<p>The reverse-log machinery is waiting for a positive number.</p>
			</section>
		{/if}
	</div>
</RoomShell>
