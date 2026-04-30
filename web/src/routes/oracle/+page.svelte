<script lang="ts">
	import RoomShell from '$lib/components/museum/RoomShell.svelte';
	import OracleExperience from '$lib/components/oracle/OracleExperience.svelte';
</script>

<svelte:head>
	<title>Room 1: How your number relates to e</title>
</svelte:head>

<RoomShell
	kicker="Room 1"
	title="How your number relates to e"
	subtitle="The original oracle chamber. Give the museum a positive number and it will reveal how close it already was to Euler."
	accent="room-oracle"
>
	<OracleExperience />
</RoomShell>
