<script lang="ts">
	import { goto } from '$app/navigation';
	import { onMount } from 'svelte';

	const roomMap: Record<string, string> = {
		a: '/',
		o: '/oracle',
		r: '/reverse-log',
		w: '/what-is-e',
		y: '/why-e',
		p: '/playground',
		d: '/digits',
		i: '/eulers-identity',
		f: '/finance',
		e: '/entropy',
		h: '/decay',
		b: '/black-holes'
	};

	let pendingGo = false;
	let timer: ReturnType<typeof setTimeout> | null = null;

	function resetPending() {
		pendingGo = false;
		if (timer) clearTimeout(timer);
		timer = null;
	}

	onMount(() => {
		const onKeyDown = (event: KeyboardEvent) => {
			const target = event.target as HTMLElement | null;
			if (
				target &&
				(target.tagName === 'INPUT' ||
					target.tagName === 'TEXTAREA' ||
					target.isContentEditable)
			) {
				return;
			}

			if (!pendingGo) {
				if (event.key.toLowerCase() === 'g') {
					pendingGo = true;
					timer = setTimeout(resetPending, 900);
				}
				return;
			}

			const nextRoute = roomMap[event.key.toLowerCase()];
			if (nextRoute) {
				event.preventDefault();
				void goto(nextRoute);
			}
			resetPending();
		};

		window.addEventListener('keydown', onKeyDown);
		return () => {
			window.removeEventListener('keydown', onKeyDown);
			resetPending();
		};
	});
</script>
