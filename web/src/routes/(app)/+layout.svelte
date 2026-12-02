<script lang="ts">
	import { Plus } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { untrack } from 'svelte';
	import { reportError } from '$lib/actions';
	import BottomNav from '$lib/components/BottomNav.svelte';
	import ItemSheet from '$lib/components/ItemSheet.svelte';
	import PinDialog from '$lib/components/PinDialog.svelte';
	import RegularSheet from '$lib/components/RegularSheet.svelte';
	import Sidebar from '$lib/components/Sidebar.svelte';
	import TopBar from '$lib/components/TopBar.svelte';
	import WelcomeTour from '$lib/components/WelcomeTour.svelte';
	import { data, loadShared, view } from '$lib/data.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import { api } from '$lib/api';
	import { privacy } from '$lib/privacy.svelte';
	import { session } from '$lib/stores.svelte';
	import { ui } from '$lib/ui.svelte';

	let { children } = $props();

	const onMonth = $derived(page.url.pathname === '/');
	const onRegulars = $derived(page.url.pathname.startsWith('/regulars'));

	// Groups and regulars, once per sign-in.
	$effect(() => {
		if (session.me)
			untrack(() => {
				loadShared().catch(reportError);
				api.privacy().then((p) => (privacy.hasPin = p.has_pin)).catch(() => {});
			});
	});

	// The app icon's shortcuts: /?add=item and /regulars?add=1.
	$effect(() => {
		if (!data.loaded) return;
		const q = page.url.searchParams;
		untrack(() => {
			if (q.get('add') === 'item') {
				ui.item = { month: view.month };
				goto(page.url.pathname, { replace: true });
			}
		});
	});

	// "n" adds a row from anywhere (not while typing).
	function onKey(e: KeyboardEvent) {
		const el = e.target as HTMLElement;
		if (e.key !== 'n' || e.ctrlKey || e.metaKey || e.altKey || ui.item || ui.regular) return;
		if (el.closest('input, textarea, select, [contenteditable], [role=dialog]')) return;
		e.preventDefault();
		ui.item = { month: view.month };
	}
</script>

<svelte:window onkeydown={onKey} />

{#if session.me && data.loaded}
	<div class="min-h-dvh lg:flex">
		<aside class="hidden lg:block sticky top-0 h-dvh shrink-0 overflow-y-auto border-r border-border bg-surface/40">
			<Sidebar />
		</aside>
		<div class="flex-1 min-w-0 flex flex-col">
			<TopBar />
			<main class="flex-1 px-4 lg:px-8 pb-32 lg:pb-10 w-full max-w-[1100px] mx-auto">
				{@render children()}
			</main>
		</div>
	</div>

	{#if onMonth || onRegulars}
		<button
			class="lg:hidden fixed right-4 z-30 bottom-[calc(4.75rem+env(safe-area-inset-bottom))] size-14 rounded-2xl
				bg-primary text-on-primary shadow-lg shadow-primary/30 flex items-center justify-center active:scale-95 transition-transform"
			aria-label={onRegulars ? t('regular.add') : t('item.add')}
			onclick={() => (onRegulars ? (ui.regular = {}) : (ui.item = { month: view.month }))}
		>
			<Plus size={26} strokeWidth={2.4} />
		</button>
	{/if}
	<BottomNav />

	{#if ui.item}
		<ItemSheet month={ui.item.month} edit={ui.item.edit} />
	{/if}
	{#if ui.regular}
		<RegularSheet edit={ui.regular.edit} preset={ui.regular.preset} />
	{/if}

	{#if privacy.asking}
		<PinDialog />
	{/if}

	{#if ui.tour || !session.me.tour_seen}
		<WelcomeTour onclose={() => (ui.tour = false)} />
	{/if}
{/if}
