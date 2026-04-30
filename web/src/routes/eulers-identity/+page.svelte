<script lang="ts">
	import { onMount } from 'svelte';

	import MathText from '$lib/components/MathText.svelte';
	import MathNote from '$lib/components/museum/MathNote.svelte';
	import RoomShell from '$lib/components/museum/RoomShell.svelte';
	import { formatPrecise } from '$lib/format';
	import type { IdentityPoint, IdentityValue } from '$lib/types';
	import { identityValue, sampleUnitCircle, warmEngine } from '$lib/wasm';

	let thetaSlider = $state(50);
	let terms = $state(8);
	let witnessX = $state(Math.PI);
	let circle = $state<IdentityPoint[]>([]);
	let value = $state<IdentityValue | null>(null);

	const theta = $derived((thetaSlider / 100) * Math.PI * 2);

	function factorial(n: number) {
		let product = 1;
		for (let i = 2; i <= n; i += 1) product *= i;
		return product;
	}

	function complexPowerImag(k: number) {
		const cycle = k % 4;
		if (cycle === 0) return { real: 1, imag: 0 };
		if (cycle === 1) return { real: 0, imag: 1 };
		if (cycle === 2) return { real: -1, imag: 0 };
		return { real: 0, imag: -1 };
	}

	function truncatedExpSeries(x: number, termCount: number) {
		let real = 0;
		let imag = 0;
		for (let k = 0; k < termCount; k += 1) {
			const coeff = x ** k / factorial(k);
			const unit = complexPowerImag(k);
			real += coeff * unit.real;
			imag += coeff * unit.imag;
		}
		return { real, imag };
	}

	function truncatedCosSin(x: number, termCount: number) {
		let real = 0;
		let imag = 0;
		for (let k = 0; k < termCount; k += 1) {
			const even = 2 * k;
			const odd = 2 * k + 1;
			real += ((k % 2 === 0 ? 1 : -1) * x ** even) / factorial(even);
			imag += ((k % 2 === 0 ? 1 : -1) * x ** odd) / factorial(odd);
		}
		return { real, imag };
	}

	const expSeries = $derived(truncatedExpSeries(witnessX, terms));
	const cosSinSeries = $derived(truncatedCosSin(witnessX, Math.max(2, terms)));
	const exactWitness = $derived({ real: Math.cos(witnessX), imag: Math.sin(witnessX) });

	function planePoint(real: number, imag: number, width = 280, height = 280, scale = 1.6) {
		return {
			x: width / 2 + (real / scale) * (width * 0.42),
			y: height / 2 - (imag / scale) * (height * 0.42)
		};
	}

	async function refreshTheta() {
		value = await identityValue(theta);
	}

	onMount(() => {
		void warmEngine().then(async () => {
			circle = await sampleUnitCircle(160);
			await refreshTheta();
		});
	});

	$effect(() => {
		theta;
		if (!circle.length) return;
		void refreshTheta();
	});

	const circlePath = $derived(
		circle.map((point, index) => `${index === 0 ? 'M' : 'L'} ${120 + point.x * 96} ${120 - point.y * 96}`).join(' ')
	);

	const activePoint = $derived(value ? planePoint(value.real, value.imag, 240, 240, 1.15) : null);
	const expPoint = $derived(planePoint(expSeries.real, expSeries.imag));
	const cosPoint = $derived(planePoint(cosSinSeries.real, cosSinSeries.imag));
	const exactPoint = $derived(planePoint(exactWitness.real, exactWitness.imag));
</script>

<svelte:head>
	<title>Room 7: Euler’s identity</title>
</svelte:head>

<RoomShell
	kicker="Room 7"
	title="Euler’s identity"
	subtitle="A wing where the exponential escapes the real line, loops around the unit circle, and lands on the most famous equation in mathematics."
	accent="room-identity"
>
	<div class="page-shell room-page">
		<section class="identity-grid">
			<div class="section-card silver">
				<p class="eyebrow">Unit-circle console</p>
				<label class="slider-label">
					<span>Angle θ = {formatPrecise(theta, 3)} rad</span>
					<input type="range" min="0" max="100" bind:value={thetaSlider} />
				</label>

				<svg viewBox="0 0 240 240" class="complex-plane">
					<line x1="20" y1="120" x2="220" y2="120" class="axis" />
					<line x1="120" y1="20" x2="120" y2="220" class="axis" />
					<path d={circlePath} class="unit-circle-path" />
					{#if activePoint && value}
						<line x1="120" y1="120" x2={activePoint.x} y2={activePoint.y} class="identity-ray" />
						<circle cx={activePoint.x} cy={activePoint.y} r="6" class="identity-active" />
						<circle cx="24" cy="120" r="5" class="identity-minus-one" />
					{/if}
				</svg>

				{#if value}
					<div class="metric-grid">
						<article>
							<p class="metric-label"><MathText latex={'e^{i\\theta}'} /></p>
							<p class="metric-value">
								{formatPrecise(value.real, 4)} + {formatPrecise(value.imag, 4)}i
							</p>
						</article>
						<article>
							<p class="metric-label">Magnitude</p>
							<p class="metric-value">{formatPrecise(value.magnitude, 4)}</p>
						</article>
						<article>
							<p class="metric-label"><MathText latex={'\\left|e^{i\\theta}+1\\right|'} /></p>
							<p class="metric-value">{formatPrecise(value.magnitudePlusOne, 6)}</p>
						</article>
					</div>
				{/if}

				<MathNote>
					<p>
						Euler’s formula says
						<MathText latex={'e^{i\\theta}=\\cos(\\theta)+i\\sin(\\theta)'} />,
						so complex exponentials trace the unit circle. At
						<MathText latex={'\\theta=\\pi'} />, the point is exactly -1, which collapses
						<MathText latex={'e^{i\\pi}+1'} /> to 0.
					</p>
				</MathNote>
			</div>

			<div class="section-card teal">
				<p class="eyebrow">Taylor witness</p>
				<label class="slider-label">
					<span>Witness angle x = {formatPrecise(witnessX, 3)} rad</span>
					<input type="range" min="-3.1416" max="3.1416" step="0.01" bind:value={witnessX} />
				</label>
				<label class="slider-label">
					<span>Terms = {terms}</span>
					<input type="range" min="2" max="18" step="1" bind:value={terms} />
				</label>

				<svg viewBox="0 0 280 280" class="complex-plane witness-plane">
					<line x1="20" y1="140" x2="260" y2="140" class="axis" />
					<line x1="140" y1="20" x2="140" y2="260" class="axis" />
					<circle cx="140" cy="140" r="118" class="unit-circle-ring" />
					<circle cx={exactPoint.x} cy={exactPoint.y} r="6" class="identity-exact" />
					<circle cx={expPoint.x} cy={expPoint.y} r="5" class="identity-exp-series" />
					<circle cx={cosPoint.x} cy={cosPoint.y} r="5" class="identity-cos-series" />
				</svg>

				<div class="metric-grid">
					<article>
						<p class="metric-label">exp series</p>
						<p class="metric-value">
							{formatPrecise(expSeries.real, 4)} + {formatPrecise(expSeries.imag, 4)}i
						</p>
					</article>
					<article>
						<p class="metric-label">cos + i sin</p>
						<p class="metric-value">
							{formatPrecise(cosSinSeries.real, 4)} + {formatPrecise(cosSinSeries.imag, 4)}i
						</p>
					</article>
					<article>
						<p class="metric-label">Exact point</p>
						<p class="metric-value">
							{formatPrecise(exactWitness.real, 4)} + {formatPrecise(exactWitness.imag, 4)}i
						</p>
					</article>
				</div>

				<MathNote>
					<p>
						Expanding
						<MathText latex={'e^x=\\sum_{k=0}^{\\infty}\\frac{x^k}{k!}'} /> and substituting
						<MathText latex={'x=i\\theta'} /> splits the even powers into
						<MathText latex={'\\cos(\\theta)'} /> and the odd powers into
						<MathText latex={'i\\sin(\\theta)'} />. The two series are not merely similar;
						they
						are the same identity sorted by parity.
					</p>
				</MathNote>
			</div>
		</section>
	</div>
</RoomShell>
