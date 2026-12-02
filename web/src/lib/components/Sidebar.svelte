<script lang="ts">
	import { LogOut, Plus } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { api } from '$lib/api';
	import { clearApiCache } from '$lib/cache';
	import { view } from '$lib/data.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import { NAV, isActive } from '$lib/nav';
	import { currentMe, session } from '$lib/stores.svelte';
	import { ui } from '$lib/ui.svelte';
	import Logo from './Logo.svelte';
	import PrivacyToggle from './PrivacyToggle.svelte';

	const me = $derived(currentMe());
	const path = $derived(page.url.pathname);

	async function signOut() {
		await api.logout().catch(() => {});
		await clearApiCache();
		session.me = null;
		goto('/login');
	}
</script>

<nav class="flex flex-col h-full w-60 px-3 py-4 gap-1" aria-label="Main">
	<a href="/" class="flex items-center px-3 mb-1" aria-label="Monnoly"><Logo size={32} wordmark /></a>
	<div class="px-3 mb-4 text-xs font-medium text-muted truncate">{me.display_name}</div>
	<button class="btn-primary h-11 mb-4 shadow-sm" onclick={() => (ui.item = { month: view.month })}>
		<Plus size={19} />{t('item.add')}
	</button>
	{#each NAV as item (item.href)}
		{@const active = isActive(item.href, path)}
		<a
			href={item.href}
			class="flex items-center gap-3 px-3 h-10 rounded-xl text-[0.93rem] transition-colors
				{active ? 'bg-primary-soft text-primary font-semibold' : 'text-text hover:bg-surface-2'}"
			aria-current={active ? 'page' : undefined}
		>
			<item.icon size={19} />
			<span class="flex-1">{t(item.label)}</span>
		</a>
	{/each}
	<div class="mt-auto"></div>
	<PrivacyToggle wide />
	<button class="flex items-center gap-3 px-3 h-10 rounded-xl text-[0.93rem] text-muted hover:bg-surface-2" onclick={signOut}>
		<LogOut size={19} />{t('common.signOut')}
	</button>
</nav>
