<script lang="ts">
	import Placard from '$lib/components/museum/Placard.svelte';
	import RoomShell from '$lib/components/museum/RoomShell.svelte';

	const rooms = [
		{
			href: '/oracle',
			room: 'Room 1',
			title: 'How your number relates to e',
			description:
				'The existing oracle chamber. Type a number and let Rust explain how it already belonged to Euler.'
		},
		{
			href: '/reverse-log',
			room: 'Room 2',
			title: 'Reverse logarithm explorer',
			description:
				'Take a chosen number as a logarithm and reveal the absurd scale hiding behind its exponential counterpart.'
		},
		{
			href: '/what-is-e',
			room: 'Room 3',
			title: 'What is e?',
			description:
				'A guided introduction that mixes whimsy, limit definitions, and derivative facts.'
		},
		{
			href: '/why-e',
			room: 'Room 4',
			title: 'Why e is special',
			description:
				'An exhibit of the places mathematicians keep stumbling into e.'
		},
		{
			href: '/playground',
			room: 'Room 5',
			title: 'The self-deriving function',
			description:
				'Drag the multiplier and watch the exponential family differentiate into itself.'
		},
		{
			href: '/digits',
			room: 'Room 6',
			title: 'The infinite digits chamber',
			description:
				'Search the first 10,000 digits of e and see whether your number hides inside them.'
		},
		{
			href: '/eulers-identity',
			room: 'Room 7',
			title: 'Euler’s identity',
			description:
				'Watch Euler’s complex exponential trace the unit circle and collapse into its famous identity.'
		},
		{
			href: '/finance',
			room: 'Room 8',
			title: 'e in finance',
			description:
				'Compound, discount, and watch discrete growth approach its continuous exponential limit.'
		},
		{
			href: '/entropy',
			room: 'Room 9',
			title: 'e in entropy',
			description:
				'Turn slider-built probability distributions into Shannon entropy and Boltzmann logs.'
		},
		{
			href: '/decay',
			room: 'Room 10',
			title: 'e in radioactive decay',
			description:
				'Explore half-lives, decay constants, isotope presets, and the exact exponential curve.'
		},
		{
			href: '/black-holes',
			room: 'Room 11',
			title: 'e in black holes',
			description:
				'Follow entropy, Hawking radiation, and horizon thermodynamics to their honest e-links.'
		}
	];
</script>

<svelte:head>
	<title>The Museum of e</title>
</svelte:head>

<RoomShell
	kicker="Atrium"
	title="The Museum of e"
	subtitle="An interactive mathematical museum devoted to the constant that keeps appearing whenever change refuses to happen in discrete steps."
	accent="museum-atrium"
>
	<div class="page-shell atrium-shell">
		<section class="atrium-hero">
			<div>
				<p class="eyebrow">Updated vision</p>
				<h2>This is no longer only a calculator.</h2>
				<p class="section-copy">
					It is a collection of rooms: some computational, some visual, some philosophical,
					all organized around Euler’s number and its strange habit of showing up everywhere.
				</p>
			</div>
			<div class="atrium-note">
				<p class="metric-label">Current state</p>
				<p class="readout-line">Eleven rooms, one constant, unlimited grandiosity.</p>
				<p class="metric-note">
					Start in the oracle if you want numbers. Wander elsewhere if you want reasons.
				</p>
			</div>
		</section>

		<section class="placard-grid">
			{#each rooms as room}
				<Placard {...room} />
			{/each}
		</section>
	</div>
</RoomShell>
