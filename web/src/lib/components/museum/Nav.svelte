<script lang="ts">
	import { page } from '$app/state';
	import { onMount } from 'svelte';

	import ExplainToggle from '$lib/components/ExplainToggle.svelte';
	import { showExplanation } from '$lib/stores/settings';

	const groups = [
		{
			label: 'Original exhibits',
			items: [
				{ href: '/', label: 'Atrium' },
				{ href: '/oracle', label: 'I · Oracle' },
				{ href: '/reverse-log', label: 'II · Reverse' },
				{ href: '/what-is-e', label: 'III · What is e?' },
				{ href: '/why-e', label: 'IV · Why e' },
				{ href: '/playground', label: 'V · Playground' },
				{ href: '/digits', label: 'VI · Digits' }
			]
		},
		{
			label: 'New wings',
			items: [
				{ href: '/eulers-identity', label: 'VII · Identity' },
				{ href: '/finance', label: 'VIII · Finance' },
				{ href: '/entropy', label: 'IX · Entropy' },
				{ href: '/decay', label: 'X · Decay' },
				{ href: '/black-holes', label: 'XI · Black holes' }
			]
		}
	];

	function handleToggle(nextValue: boolean) {
		showExplanation.set(nextValue);
	}

	function isActive(href: string) {
		if (href === '/') return page.url.pathname === '/';
		return page.url.pathname === href || page.url.pathname.startsWith(`${href}/`);
	}

	const SHOW_TOP = 48;
	const HIDE_AFTER = 72;
	const SCROLL_DELTA = 4;

	let hidden = $state(false);

	onMount(() => {
		let lastY = window.scrollY;

		function handleScroll() {
			const currentY = window.scrollY;
			const delta = currentY - lastY;

			if (currentY < SHOW_TOP) {
				hidden = false;
			} else if (delta > SCROLL_DELTA && currentY > HIDE_AFTER) {
				hidden = true;
			}

			lastY = currentY;
		}

		window.addEventListener('scroll', handleScroll, { passive: true });
		return () => {
			window.removeEventListener('scroll', handleScroll);
		};
	});
</script>

<nav class:nav-hidden={hidden} class="museum-nav">
	<a href="/" class="museum-mark">
		<span class="eyebrow">Museum of e</span>
		<strong>Euler’s halls of continuous change</strong>
	</a>

	<div class="museum-links">
		{#each groups as group, groupIndex}
			<div class="museum-group">
				<span class="museum-group-label">{group.label}</span>
				<div class="museum-group-links">
					{#each group.items as item}
						<a href={item.href} class:active={isActive(item.href)}>{item.label}</a>
					{/each}
				</div>
			</div>
			{#if groupIndex < groups.length - 1}
				<div class="museum-divider" aria-hidden="true"></div>
			{/if}
		{/each}
	</div>

	<div class="museum-nav-toggle">
		<ExplainToggle checked={$showExplanation} onToggle={handleToggle} />
	</div>
</nav>
