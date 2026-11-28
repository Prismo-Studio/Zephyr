<script lang="ts">
	import PrefSection from './PrefSection.svelte';
	import PrefRow from './PrefRow.svelte';
	import Toggle from '$lib/components/ui/Toggle.svelte';
	import Input from '$lib/components/ui/Input.svelte';
	import type { Game, GamePrefs, Prefs } from '$lib/types';
	import { m } from '$lib/paraglide/messages';
	import { i18nState } from '$lib/i18nCore.svelte';

	type Props = {
		prefs: Prefs;
		game: Game;
		onsave: () => Promise<void>;
	};

	let { prefs, game, onsave }: Props = $props();

	function gamePrefs(): GamePrefs {
		prefs.gamePrefs[game.slug] ??= {
			dirOverride: null,
			customArgs: [],
			customArgsEnabled: false,
			launchMode: { type: 'launcher' },
			platform: null
		};
		return prefs.gamePrefs[game.slug];
	}

	let direct = $derived(prefs.gamePrefs[game.slug]?.launchMode.type === 'direct');
	let argsText = $state('');

	$effect(() => {
		const current = prefs.gamePrefs[game.slug];
		argsText = current?.customArgsEnabled ? (current.customArgs ?? []).join(' ') : '';
	});

	function setDirect(value: boolean) {
		gamePrefs().launchMode = value
			? { type: 'direct', content: { instances: 1, intervalSecs: 10 } }
			: { type: 'launcher' };
		onsave();
	}

	function saveArgs() {
		const args = argsText.split(/\s+/).filter(Boolean);
		const current = gamePrefs();
		current.customArgs = args;
		current.customArgsEnabled = args.length > 0;
		onsave();
	}
</script>

<PrefSection
	icon="mdi:rocket-launch"
	title={(i18nState.locale && m.prefs_launch_title({ game: game.name })) ?? ''}
>
	<PrefRow
		title={(i18nState.locale && m.prefs_launch_direct_title()) ?? ''}
		description={(i18nState.locale && m.prefs_launch_direct_content()) ?? ''}
	>
		{#snippet control()}
			<Toggle checked={direct} onchange={setDirect} />
		{/snippet}
	</PrefRow>

	<PrefRow
		title={(i18nState.locale && m.prefs_launch_args_title()) ?? ''}
		description={(i18nState.locale && m.prefs_launch_args_content()) ?? ''}
	>
		{#snippet control()}
			<div class="args">
				<Input
					bind:value={argsText}
					placeholder="-force-vulkan"
					onblur={saveArgs}
					onkeydown={(e) => e.key === 'Enter' && saveArgs()}
				/>
			</div>
		{/snippet}
	</PrefRow>
</PrefSection>

<style>
	.args {
		width: 220px;
		flex-shrink: 0;
	}
</style>
