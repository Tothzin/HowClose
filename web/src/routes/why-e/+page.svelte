<script lang="ts">
	import MathText from '$lib/components/MathText.svelte';
	import MathNote from '$lib/components/museum/MathNote.svelte';
	import RoomShell from '$lib/components/museum/RoomShell.svelte';
	import { formatNumber, formatPrecise } from '$lib/format';

	let periods = $state(12);
	let lambda = $state(3);
	let odeSteps = $state(8);

	const compounding = $derived((1 + 1 / periods) ** periods);
	const odeApprox = $derived((1 + 1 / odeSteps) ** odeSteps);

	function poisson(lambdaValue: number, k: number) {
		let factorial = 1;
		for (let i = 2; i <= k; i += 1) factorial *= i;
		return Math.exp(-lambdaValue) * lambdaValue ** k / factorial;
	}

	const bars = $derived(
		Array.from({ length: 8 }, (_, k) => ({
			k,
			value: poisson(lambda, k)
		}))
	);
</script>

<svelte:head>
	<title>Room 4: Why e is special</title>
</svelte:head>

<RoomShell
	kicker="Room 4"
	title="Why e is special"
	subtitle="An exhibit of the reasons mathematicians keep rediscovering the same constant in wildly different contexts."
	accent="room-why"
>
	<div class="page-shell room-page">
		<section class="why-grid">
			<div class="section-card silver">
				<p class="eyebrow">Slope equals value</p>
				<h2>There is exactly one exponential base with this habit.</h2>
				<p class="section-copy">
					For <MathText latex={'e^x'} />, the function and its derivative are identical. That
					makes e the natural base whenever a rate of change is proportional to the quantity
					itself.
				</p>
				<div class="hero-equation">
					<MathText latex={'\\frac{d}{dx}e^x=e^x'} display={true} />
				</div>
				<MathNote>
					<p>
						If <MathText latex={"y'=y"} />, then the solution must reproduce itself under
						differentiation. That singles out <MathText latex={'e^x'} /> as the natural language
						for proportional growth and decay.
					</p>
				</MathNote>
			</div>

			<div class="section-card gold">
				<p class="eyebrow">Continuous compounding</p>
				<label class="slider-label">
					<span>Compounding periods per year: {periods}</span>
					<input type="range" min="1" max="3650" step="1" bind:value={periods} />
				</label>
				<p class="hero-equation">{formatPrecise(compounding, 8)}</p>
				<p class="metric-note">
					The more often you compound <MathText latex={'\\left(1+\\frac{1}{n}\\right)^n'} />,
					the more the result converges to <MathText latex={'e'} />.
				</p>
				<MathNote>
					<p>
						Discrete compounding gives <MathText latex={'\\left(1+\\frac{r}{n}\\right)^{nt}'} />.
						Setting <MathText latex={'r=1'} /> and <MathText latex={'t=1'} /> leaves
						<MathText latex={'\\left(1+\\frac{1}{n}\\right)^n'} />, whose infinite-frequency
						limit is <MathText latex={'e'} />.
					</p>
				</MathNote>
			</div>

			<div class="section-card teal">
				<p class="eyebrow">Probability</p>
				<label class="slider-label">
					<span>Poisson rate λ = {formatNumber(lambda, 1)}</span>
					<input type="range" min="1" max="8" step="0.5" bind:value={lambda} />
				</label>
				<div class="bar-strip">
					{#each bars as bar}
						<div class="bar-card">
							<div class="bar-fill" style:height={`${bar.value * 220}px`}></div>
							<span>{bar.k}</span>
						</div>
					{/each}
				</div>
				<p class="metric-note">
					Every bar includes the normalization term <MathText latex={'e^{-\\lambda}'} />.
				</p>
				<MathNote>
					<p>
						The Poisson mass function is
						<MathText latex={'P(X=k)=e^{-\\lambda}\\frac{\\lambda^k}{k!}'} />. The factor
						<MathText latex={'e^{-\\lambda}'} /> ensures the whole distribution sums to 1 after
						the exponential series is expanded.
					</p>
				</MathNote>
			</div>

			<div class="section-card violet">
				<p class="eyebrow">Differential equations</p>
				<label class="slider-label">
					<span>Euler steps for the self-reproducing ODE: {odeSteps}</span>
					<input type="range" min="1" max="40" step="1" bind:value={odeSteps} />
				</label>
				<p class="hero-equation">{formatPrecise(odeApprox, 8)}</p>
				<p class="metric-note">
					The discrete approximation after one unit of time is
					<MathText latex={'\\left(1+\\frac{1}{n}\\right)^n'} />, which again drifts toward
					<MathText latex={'e'} />.
				</p>
				<MathNote>
					<p>
						Euler stepping for <MathText latex={"y'=y"} /> uses
						<MathText latex={'y_{m+1}=y_m(1+\\Delta t)'} />. After n steps across one unit of
						time, <MathText latex={'\\Delta t=\\frac{1}{n}'} /> and the approximation becomes
						exactly <MathText latex={'\\left(1+\\frac{1}{n}\\right)^n'} />.
					</p>
				</MathNote>
			</div>
		</section>

		<section class="section-card rose future-wing">
			<p class="eyebrow">Connected wing</p>
			<h2>Euler’s identity now has its own room</h2>
			<p class="section-copy">
				Complex analysis compresses e, i, π, 1, and 0 into one line:
				<strong><MathText latex={'e^{i\\pi}+1=0'} /></strong>. Visit Room 7 to watch that
				equality happen on the
				unit circle.
			</p>
		</section>
	</div>
</RoomShell>
