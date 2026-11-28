<script lang="ts">
	import Icon from '@iconify/svelte';

	type Props = {
		uuid: string;
		icon?: string | null;
		source?: string | null;
		extraClass?: string;
	};

	let { uuid, icon, source, extraClass = '' }: Props = $props();

	let kind = $derived.by(() => {
		if (uuid.startsWith('curseforge:') || uuid.startsWith('zephyr-server:')) {
			return { src: '/logos/curseforge.png', alt: 'CF' };
		}
		if (uuid.startsWith('nexusmods:')) {
			return { src: '/logos/nexusmods.png', alt: 'NX' };
		}
		if (uuid.startsWith('zephyrmods:')) {
			return { src: '/logo.png', alt: 'Zephyr Mods' };
		}
		if (icon && icon.includes('Prismo-Studio/zephyr-mods')) {
			return { src: '/logo.png', alt: 'Zephyr Mods' };
		}
		return null;
	});
</script>

{#if source === 'hexium'}
	<span class="z-hexium-badge {extraClass}" title="Hexium">
		<Icon icon="mdi:hexagon-multiple" />
	</span>
{:else if kind}
	<img src={kind.src} alt={kind.alt} class={extraClass} />
{/if}

<style>
	.z-hexium-badge {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		background: #1c1f2b;
		color: #f5a524;
		font-size: 11px;
	}
</style>
