<script lang="ts">
	let {
		href,
		room,
		title,
		description
	}: {
		href: string;
		room: string;
		title: string;
		description: string;
	} = $props();
</script>

<a class="placard" {href}>
	<p class="eyebrow">{room}</p>
	<h3>{title}</h3>
	<p>{description}</p>
	<span class="placard-link">Enter room</span>
</a>
