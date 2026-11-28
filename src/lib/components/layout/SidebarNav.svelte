<script lang="ts">
	import Icon from '@iconify/svelte';
	import Tooltip from '$lib/components/ui/Tooltip.svelte';
	import { onMount } from 'svelte';
	import { m } from '$lib/paraglide/messages';
	import { i18nState } from '$lib/i18nCore.svelte';
	import plugins from '$lib/state/plugins.svelte';
	import Modal from '$lib/components/ui/Modal.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import { open as openExternal } from '@tauri-apps/plugin-shell';

	const DISCORD_URL = 'https://discord.gg/UqTgDf6m9b';

	let discordOpen = $state(false);

	function joinDiscord() {
		discordOpen = false;
		openExternal(DISCORD_URL);
	}

	type NavItem = {
		path: string;
		icon: string;
		label: () => string;
		requiresPlugin?: string;
	};

	const navItems: NavItem[] = [
		{ path: '/dashboard', icon: 'mdi:view-dashboard', label: () => m.navBar_label_home() },
		{ path: '/', icon: 'mdi:package-variant', label: () => m.navBar_label_mods() },
		{ path: '/browse', icon: 'mdi:store-search', label: () => m.navBar_label_browse() },
		{ path: '/profiles', icon: 'mdi:account-group', label: () => m.menuBar_profile_title() },
		{ path: '/config', icon: 'mdi:cog', label: () => m.navBar_label_config() },
		{
			path: '/randomizer',
			icon: 'mdi:dice-multiple',
			label: () => m.randomizer_title(),
			requiresPlugin: 'archipelago'
		},
		{ path: '/plugins', icon: 'mdi:puzzle', label: () => m.navBar_label_plugins() },
		{ path: '/prefs', icon: 'mdi:tune-vertical', label: () => m.navBar_label_settings() }
	];

	const visibleItems = $derived.by(() => {
		const base = navItems.filter(
			(item) => !item.requiresPlugin || plugins.isEnabled(item.requiresPlugin)
		);

		// Dynamic items for feature plugins (dev or registry). The label comes
		// from the manifest's optional `sidebarLabel` field, falling back to
		// `name`. Built-in features (archipelago) own their slot above so we
		// skip them here.
		const dynamic: NavItem[] = plugins.list
			.filter((p) => p.kind === 'feature' && p.enabled && !p.builtIn)
			.map((p) => ({
				path: `/plugins/feature/${p.id}`,
				icon: p.sidebarIcon || 'mdi:puzzle-outline',
				label: () => p.sidebarLabel || p.name
			}));

		// Insert dynamic items just before the Plugins nav so they live with
		// the other content pages, not after Settings.
		const pluginsIdx = base.findIndex((i) => i.path === '/plugins');
		if (pluginsIdx >= 0 && dynamic.length > 0) {
			return [...base.slice(0, pluginsIdx), ...dynamic, ...base.slice(pluginsIdx)];
		}
		return [...base, ...dynamic];
	});

	let currentPath = $state(window.location.pathname);

	// Mirror the routing state by watching popstate AND patching pushState — SvelteKit's
	// client navigation goes through history.pushState without firing a popstate event.
	onMount(() => {
		const update = () => {
			currentPath = window.location.pathname;
		};
		window.addEventListener('popstate', update);
		const origPush = history.pushState.bind(history);
		history.pushState = function (data: any, unused: string, url?: string | URL | null) {
			origPush(data, unused, url);
			currentPath = window.location.pathname;
		};
		return () => {
			window.removeEventListener('popstate', update);
			history.pushState = origPush;
		};
	});

	function isActive(path: string): boolean {
		if (path === '/') return currentPath === '/';
		if (currentPath !== path && !currentPath.startsWith(path + '/')) return false;
		const longer = visibleItems.find(
			(i) =>
				i.path !== path &&
				i.path.length > path.length &&
				(currentPath === i.path || currentPath.startsWith(i.path + '/'))
		);
		return !longer;
	}
</script>

<nav class="z-sidebar-nav">
	{#each visibleItems as item (item.path)}
		<Tooltip text={i18nState.locale && item.label()} position="right" delay={300}>
			<a href={item.path} class="z-nav-item" class:active={isActive(item.path)}>
				<Icon icon={item.icon} class="z-nav-icon" />
				<span class="z-nav-label">{i18nState.locale && item.label()}</span>
				{#if isActive(item.path)}
					<span class="z-nav-indicator"></span>
				{/if}
			</a>
		</Tooltip>
	{/each}

	<Tooltip text={i18nState.locale && m.navBar_label_discord()} position="right" delay={300}>
		<button type="button" class="z-nav-item z-nav-discord" onclick={() => (discordOpen = true)}>
			<Icon icon="mdi:discord" class="z-nav-icon" />
			<span class="z-nav-label">{i18nState.locale && m.navBar_label_discord()}</span>
		</button>
	</Tooltip>
</nav>

<Modal
	bind:open={discordOpen}
	title={(i18nState.locale && m.discord_title()) ?? ''}
	onclose={() => (discordOpen = false)}
>
	{#snippet children()}
		<p class="z-discord-desc">{i18nState.locale && m.discord_content()}</p>
	{/snippet}
	{#snippet actions()}
		<Button variant="ghost" onclick={() => (discordOpen = false)}>
			{i18nState.locale && m.dialog_cancel()}
		</Button>
		<Button variant="primary" onclick={joinDiscord}>
			{#snippet icon()}<Icon icon="mdi:discord" />{/snippet}
			{i18nState.locale && m.discord_join()}
		</Button>
	{/snippet}
</Modal>

<style>
	.z-sidebar-nav {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 0;
		flex: 1;
		overflow-y: auto;
		min-height: 0;
	}

	.z-nav-item {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 3px;
		padding: var(--space-sm) 0;
		border-radius: 0;
		color: var(--text-muted);
		text-decoration: none;
		transition: all var(--transition-fast);
		position: relative;
		width: 100%;
	}

	.z-nav-discord {
		border: none;
		background: none;
		cursor: pointer;
		font: inherit;
	}

	.z-nav-item.z-nav-discord:hover,
	.z-nav-item.z-nav-discord:hover :global(.z-nav-icon) {
		color: #5865f2;
	}

	.z-discord-desc {
		color: var(--text-secondary);
		line-height: 1.5;
		margin: 0;
	}

	.z-nav-item:hover {
		color: var(--text-secondary);
		background: var(--bg-hover);
	}

	.z-nav-item.active {
		color: var(--text-accent);
		background: var(--bg-active);
	}

	:global(.z-nav-icon) {
		font-size: 20px;
	}

	.z-nav-item.active :global(.z-nav-icon) {
		color: var(--text-accent);
	}

	.z-nav-label {
		font-size: 9px;
		font-weight: 600;
		letter-spacing: 0.03em;
		text-transform: uppercase;
	}

	.z-nav-indicator {
		position: absolute;
		left: -8px;
		top: 50%;
		transform: translateY(-50%);
		width: 3px;
		height: 20px;
		background: var(--accent-400);
		border-radius: 0 var(--radius-full) var(--radius-full) 0;
		box-shadow: var(--shadow-glow);
	}
</style>
