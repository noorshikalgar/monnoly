<script lang="ts">
	// The phone's top bar: the logo and a way out. On a computer the sidebar
	// does this job.
	import { LogOut } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { api } from '$lib/api';
	import { clearApiCache } from '$lib/cache';
	import { t } from '$lib/i18n/index.svelte';
	import { session } from '$lib/stores.svelte';
	import Logo from './Logo.svelte';
	import PrivacyToggle from './PrivacyToggle.svelte';

	async function signOut() {
		await api.logout().catch(() => {});
		await clearApiCache();
		session.me = null;
		goto('/login');
	}
</script>

<header class="lg:hidden sticky top-0 z-30 bg-bg/85 backdrop-blur border-b border-border pt-[env(safe-area-inset-top)]">
	<div class="flex items-center gap-2 h-14 px-4">
		<a href="/" class="mr-auto" aria-label="Monnoly"><Logo size={28} wordmark /></a>
		<PrivacyToggle />
		<button class="icon-btn" aria-label={t('common.signOut')} title={t('common.signOut')} onclick={signOut}>
			<LogOut size={19} />
		</button>
	</div>
</header>
