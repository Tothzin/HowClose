<script lang="ts">
	import { onMount } from 'svelte';

	import MathText from '$lib/components/MathText.svelte';
	import MathNote from '$lib/components/museum/MathNote.svelte';
	import RoomShell from '$lib/components/museum/RoomShell.svelte';
	import { inputValue } from '$lib/stores/input';
	import { digitsCache } from '$lib/stores/digits';
	import { computeDigits, searchDigits, warmEngine } from '$lib/wasm';

	const rowSize = 100;
	const rowHeight = 42;
	const viewportHeight = 420;

	let loading = $state(true);
	let error = $state<string | null>(null);
	let searchTerm = $state('');
	let sharedPosition = $state<number | null>(null);
	let firstPosition = $state<number | null>(null);
	let scrollTop = $state(0);
	let count = $state(10000);

	const digits = $derived($digitsCache?.digits ?? '');
	const rows = $derived.by(() => {
		const nextRows: { index: number; digits: string }[] = [];
		for (let start = 0; start < digits.length; start += rowSize) {
			nextRows.push({
				index: start,
				digits: digits.slice(start, start + rowSize)
			});
		}
		return nextRows;
	});

	const startRow = $derived(Math.max(0, Math.floor(scrollTop / rowHeight) - 2));
	const visibleRows = $derived(rows.slice(startRow, startRow + 16));
	const topSpacer = $derived(startRow * rowHeight);
	const bottomSpacer = $derived(Math.max(0, rows.length * rowHeight - topSpacer - visibleRows.length * rowHeight));
	const matches = $derived(findMatches(digits, searchTerm));
	const ribbonDigits = $derived(digits.slice(0, 300).split(''));

	function findMatches(haystack: string, needle: string) {
		if (!needle.trim()) return [] as number[];
		const cleanNeedle = needle.replace(/\D/g, '');
		if (!cleanNeedle) return [] as number[];
		const positions: number[] = [];
		let offset = 0;
		while (offset <= haystack.length - cleanNeedle.length) {
			const found = haystack.indexOf(cleanNeedle, offset);
			if (found === -1) break;
			positions.push(found + 1);
			offset = found + 1;
		}
		return positions;
	}

	function renderHighlighted(rowDigits: string, rowStart: number) {
		const cleanNeedle = searchTerm.replace(/\D/g, '');
		if (!cleanNeedle) return rowDigits;

		let cursor = 0;
		let html = '';
		const rowEnd = rowStart + rowDigits.length;

		for (const position of matches) {
			const matchStart = position - 1;
			const matchEnd = matchStart + cleanNeedle.length;
			if (matchEnd <= rowStart || matchStart >= rowEnd) continue;

			const localStart = Math.max(0, matchStart - rowStart);
			const localEnd = Math.min(rowDigits.length, matchEnd - rowStart);
			html += escapeHtml(rowDigits.slice(cursor, localStart));
			html += `<mark>${escapeHtml(rowDigits.slice(localStart, localEnd))}</mark>`;
			cursor = localEnd;
		}

		html += escapeHtml(rowDigits.slice(cursor));
		return html;
	}

	function escapeHtml(value: string) {
		return value
			.replaceAll('&', '&amp;')
			.replaceAll('<', '&lt;')
			.replaceAll('>', '&gt;');
	}

	async function ensureDigits(nextCount = count) {
		loading = true;
		error = null;
		count = nextCount;

		try {
			if (!$digitsCache || $digitsCache.count !== nextCount) {
				digitsCache.set(await computeDigits(nextCount));
			}
			firstPosition = await searchDigits(searchTerm, $digitsCache?.digits ?? '');
			sharedPosition = await searchDigits($inputValue, $digitsCache?.digits ?? '');
		} catch (caught) {
			error = caught instanceof Error ? caught.message : String(caught);
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		searchTerm;
		digits;
		void searchDigits(searchTerm, digits).then((position) => {
			firstPosition = position;
		});
	});

	$effect(() => {
		$inputValue;
		digits;
		void searchDigits($inputValue, digits).then((position) => {
			sharedPosition = position;
		});
	});

	onMount(() => {
		searchTerm = $inputValue;
		void warmEngine().then(() => ensureDigits(10000));
	});
</script>

<svelte:head>
	<title>Room 6: The infinite digits chamber</title>
</svelte:head>

<RoomShell
	kicker="Room 6"
	title="The infinite digits chamber"
	subtitle="A deep-scroll archive of e’s decimal expansion, ready to be searched for accidental patterns and personal numerological sightings."
	accent="room-digits"
>
	<div class="page-shell room-page">
		<section class="digits-shell">
			<div class="section-card silver">
				<p class="eyebrow">Archive controls</p>
				<div class="digits-toolbar">
					<label class="slider-label">
						<span>Search digits</span>
						<input
							type="text"
							bind:value={searchTerm}
							inputmode="numeric"
							placeholder="137"
						/>
					</label>
					<div class="digits-actions">
						<button type="button" onclick={() => ensureDigits(10000)}>10,000 digits</button>
						<button type="button" onclick={() => ensureDigits(20000)}>20,000 digits</button>
					</div>
				</div>

				<p class="metric-note">
					{#if loading}
						Computing the archive in Rust...
					{:else if error}
						{error}
					{:else}
						Loaded {$digitsCache?.count.toLocaleString()} digits after the decimal point.
					{/if}
				</p>

				<div class="metric-grid">
					<article>
						<p class="metric-label">Manual search</p>
						<p class="metric-value">
							{#if firstPosition}
								#{firstPosition}
							{:else}
								not found
							{/if}
						</p>
					</article>
					<article>
						<p class="metric-label">Shared input</p>
						<p class="metric-value">
							{#if sharedPosition}
								{$inputValue} at #{sharedPosition}
							{:else}
								{$inputValue} not found
							{/if}
						</p>
					</article>
					<article>
						<p class="metric-label">Occurrences</p>
						<p class="metric-value">{matches.length}</p>
					</article>
				</div>
				<MathNote>
					<p>
						The Rust engine computes digits with a scaled Taylor series, summing
						<MathText latex={'\\sum \\frac{10^{D+\\text{guard}}}{k!}'} /> using `BigUint`. Extra
						guard digits are carried during the sum so rounding errors do not leak into the
						visible prefix.
					</p>
				</MathNote>
			</div>

			<div class="section-card teal">
				<p class="eyebrow">Digit ribbon</p>
				<p class="section-copy">
					A small band of the expansion translated into color, just to remind you that even
					coincidence can look designed when it is long enough.
				</p>
				<div class="digit-ribbon">
					{#each ribbonDigits as digit}
						<span style:background={`hsl(${Number(digit) * 36} 80% 60%)`}></span>
					{/each}
				</div>
				<MathNote>
					<p>
						The color ribbon does not prove structure in the digits. It simply maps each
						decimal digit to hue so accidental local patterns become visually legible.
					</p>
				</MathNote>
			</div>
		</section>

		<section class="section-card violet">
			<p class="eyebrow">Deep scroll</p>
			<div
				class="digits-viewport"
				onscroll={(event) => (scrollTop = (event.currentTarget as HTMLDivElement).scrollTop)}
			>
				<div style:height={`${topSpacer}px`}></div>
				{#each visibleRows as row}
					<div class="digit-row">
						<span class="digit-index">{row.index + 1}</span>
						<code>{@html renderHighlighted(row.digits, row.index)}</code>
					</div>
				{/each}
				<div style:height={`${bottomSpacer}px`}></div>
			</div>
			<MathNote>
				<p>
					The chamber is virtualized: only the visible rows are rendered, while spacer blocks
					preserve the full scroll height. That keeps 10,000 to 20,000 digits responsive in
					the DOM.
				</p>
			</MathNote>
		</section>
	</div>
</RoomShell>
