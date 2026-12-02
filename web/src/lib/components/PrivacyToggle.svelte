<script lang="ts">
	import { Eye, EyeOff } from '@lucide/svelte';
	import { t } from '$lib/i18n/index.svelte';
	import { askToShow, hide, privacy } from '$lib/privacy.svelte';

	let { wide = false }: { wide?: boolean } = $props();
	const label = $derived(privacy.hidden ? t('privacy.show') : t('privacy.hide'));
</script>

{#if wide}
	<button class="flex items-center gap-3 px-3 h-10 rounded-xl text-[0.93rem] text-muted hover:bg-surface-2 w-full" aria-pressed={privacy.hidden} onclick={() => (privacy.hidden ? askToShow() : hide())}>
		{#if privacy.hidden}<EyeOff size={19} />{:else}<Eye size={19} />{/if}{label}
	</button>
{:else}
	<button class="icon-btn {privacy.hidden ? 'text-primary bg-primary-soft' : ''}" aria-label={label} title={label} aria-pressed={privacy.hidden} onclick={() => (privacy.hidden ? askToShow() : hide())}>
		{#if privacy.hidden}<EyeOff size={19} />{:else}<Eye size={19} />{/if}
	</button>
{/if}
