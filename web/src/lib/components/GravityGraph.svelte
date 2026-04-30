<script lang="ts">
	import { onMount } from 'svelte';

	import { formatNumber } from '$lib/format';
	import type { GravityField } from '$lib/types';

	let {
		gravity,
		input
	}: {
		gravity: GravityField;
		input: number;
	} = $props();

	let canvas: HTMLCanvasElement | null = null;
	let animationFrame = 0;

	function draw(progress = 1) {
		if (!canvas) return;

		const context = canvas.getContext('2d');
		if (!context) return;

		const dpr = window.devicePixelRatio || 1;
		const width = canvas.clientWidth;
		const height = canvas.clientHeight;
		canvas.width = width * dpr;
		canvas.height = height * dpr;
		context.setTransform(dpr, 0, 0, dpr, 0, 0);

		const paddingX = 36;
		const paddingY = 34;
		const centerY = height / 2;
		const span = Math.max(
			2.75,
			...gravity.guides.map((guide) => Math.abs(guide.offset)),
			...gravity.path.map((point) => Math.abs(point.x))
		);

		const scaleX = (value: number) =>
			paddingX + ((value + span) / (span * 2)) * (width - paddingX * 2);
		const scaleY = (value: number) =>
			centerY - (value / (span * 0.5)) * (height - paddingY * 2);

		context.clearRect(0, 0, width, height);

		const background = context.createLinearGradient(0, 0, width, height);
		background.addColorStop(0, 'rgba(54, 34, 102, 0.42)');
		background.addColorStop(1, 'rgba(5, 8, 18, 0.92)');
		context.fillStyle = background;
		context.fillRect(0, 0, width, height);

		for (let i = 0; i < 36; i += 1) {
			const x = ((i * 47.5) % width) + 8;
			const y = ((i * 29.75) % height) + 10;
			context.fillStyle = 'rgba(240, 240, 255, 0.06)';
			context.beginPath();
			context.arc(x, y, 1.1 + (i % 3), 0, Math.PI * 2);
			context.fill();
		}

		context.strokeStyle = 'rgba(220, 226, 255, 0.12)';
		context.lineWidth = 1;
		context.beginPath();
		context.moveTo(paddingX, centerY);
		context.lineTo(width - paddingX, centerY);
		context.stroke();

		for (const guide of gravity.guides) {
			const x = scaleX(guide.offset);
			context.strokeStyle = guide.emphasized ? 'rgba(249, 212, 125, 0.6)' : 'rgba(215, 220, 255, 0.12)';
			context.lineWidth = guide.label === 'e' ? 2 : 1;
			context.beginPath();
			context.moveTo(x, paddingY - 4);
			context.lineTo(x, height - paddingY + 4);
			context.stroke();

			context.fillStyle = guide.label === 'e' ? 'rgba(255, 232, 168, 0.95)' : 'rgba(224, 228, 255, 0.68)';
			context.font = '12px "JetBrains Mono", monospace';
			context.textAlign = 'center';
			context.fillText(guide.label, x, height - 10);
		}

		const visiblePoints = Math.max(2, Math.floor(gravity.path.length * progress));
		const segment = gravity.path.slice(0, visiblePoints);

		context.strokeStyle = 'rgba(142, 226, 255, 0.9)';
		context.lineWidth = 2.5;
		context.beginPath();
		segment.forEach((point, index) => {
			const x = scaleX(point.x);
			const y = scaleY(point.y);
			if (index === 0) {
				context.moveTo(x, y);
			} else {
				context.lineTo(x, y);
			}
		});
		context.stroke();

		for (const point of segment) {
			context.fillStyle = `rgba(173, 236, 255, ${point.opacity})`;
			context.beginPath();
			context.arc(scaleX(point.x), scaleY(point.y), point.size, 0, Math.PI * 2);
			context.fill();
		}

		const attractorX = scaleX(0);
		const attractorY = centerY;
		const aura = context.createRadialGradient(attractorX, attractorY, 0, attractorX, attractorY, 52);
		aura.addColorStop(0, 'rgba(255, 238, 175, 0.95)');
		aura.addColorStop(1, 'rgba(255, 238, 175, 0)');
		context.fillStyle = aura;
		context.beginPath();
		context.arc(attractorX, attractorY, 54, 0, Math.PI * 2);
		context.fill();

		context.fillStyle = 'rgba(255, 245, 204, 1)';
		context.beginPath();
		context.arc(attractorX, attractorY, 7, 0, Math.PI * 2);
		context.fill();
	}

	$effect(() => {
		if (!canvas) return;
		gravity.path;
		cancelAnimationFrame(animationFrame);
		const started = performance.now();

		const loop = (now: number) => {
			const progress = Math.min(1, (now - started) / 2200);
			draw(progress);
			if (progress < 1) {
				animationFrame = requestAnimationFrame(loop);
			}
		};

		animationFrame = requestAnimationFrame(loop);

		return () => cancelAnimationFrame(animationFrame);
	});

	onMount(() => {
		const resizeObserver = new ResizeObserver(() => draw(1));
		if (canvas) resizeObserver.observe(canvas);
		return () => {
			cancelAnimationFrame(animationFrame);
			resizeObserver.disconnect();
		};
	});
</script>

<section class="graph-panel">
	<div class="graph-copy">
		<p class="eyebrow">Visualization</p>
		<h2>The number’s gravitational pull toward e</h2>
		<p>
			On the log scale, <strong>{formatNumber(input, 3)}</strong> begins at
			{formatNumber(gravity.startOffset, 4)} units from the attractor and falls inward in a
			decaying orbit.
		</p>
	</div>

	<div class="graph-frame">
		<canvas bind:this={canvas} width="1200" height="420" aria-label="Animated gravity graph"></canvas>
	</div>
</section>
