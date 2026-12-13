<script lang="ts">
	// The spending categories: add your own, rename, recolour, hide. A
	// category with spending in it can be hidden but not deleted.
	import { ArrowLeft, Check, EyeOff, Plus, Trash2 } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { changed, data, reloadCategories } from '$lib/data.svelte';
	import { COLORS, ICONS } from '$lib/icons';
	import { t } from '$lib/i18n/index.svelte';
	import { toast } from '$lib/stores.svelte';
	import type { SpendCategory } from '$lib/types';
	import { confirmDialog } from '$lib/ui.svelte';
	import GroupIcon from './GroupIcon.svelte';
	import Modal from './Modal.svelte';
	import Switch from './Switch.svelte';

	let { onclose }: { onclose: () => void } = $props();

	let editing = $state<{ cat?: SpendCategory; name: string; icon: string; color: string; hidden: boolean } | null>(null);
	let busy = $state(false);

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (!editing) return;
		busy = true;
		const body = { name: editing.name, icon: editing.icon, color: editing.color, hidden: editing.hidden };
		try {
			if (editing.cat) await api.updateSpendCategory(editing.cat.id, body);
			else await api.createSpendCategory(body);
			await reloadCategories();
			changed();
			toast(t('common.saved'), 'success');
			editing = null;
		} catch (err) {
			reportError(err);
		} finally {
			busy = false;
		}
	}

	async function remove() {
		const cat = editing?.cat;
		if (!cat) return;
		const ok = await confirmDialog({ title: t('cat.deleteTitle'), message: t('cat.deleteConfirm', { name: cat.name }), confirmLabel: t('common.delete'), danger: true });
		if (!ok) return;
		try {
			await api.deleteSpendCategory(cat.id);
			await reloadCategories();
			editing = null;
		} catch (e) {
			reportError(e);
		}
	}
</script>

<Modal title={editing ? (editing.cat ? editing.cat.name : t('cat.add')) : t('spend.categories')} {onclose}>
	{#if editing}
		<form id="cat-form" class="space-y-4" onsubmit={save}>
			<button type="button" class="text-sm text-muted inline-flex items-center gap-1 hover:text-text" onclick={() => (editing = null)}><ArrowLeft size={15} />{t('spend.categories')}</button>
			<div>
				<label class="label" for="c-name">{t('item.name')}</label>
				<!-- svelte-ignore a11y_autofocus -->
				<input id="c-name" class="input" bind:value={editing.name} maxlength="40" required autofocus={!editing.name} placeholder={t('cat.namePlaceholder')} />
			</div>
			<fieldset>
				<legend class="label">{t('groups.icon')}</legend>
				<div class="grid grid-cols-6 sm:grid-cols-8 gap-2">
					{#each Object.entries(ICONS) as [key, Icon] (key)}
						<button
							type="button"
							class="h-10 rounded-xl border grid place-items-center {editing.icon === key ? 'border-primary bg-primary-soft text-primary' : 'border-border text-muted hover:bg-surface-2'}"
							aria-label={key}
							aria-pressed={editing.icon === key}
							onclick={() => (editing!.icon = key)}><Icon size={18} /></button
						>
					{/each}
				</div>
			</fieldset>
			<fieldset>
				<legend class="label">{t('groups.color')}</legend>
				<div class="flex flex-wrap gap-2">
					{#each COLORS as c (c)}
						<button
							type="button"
							class="size-9 rounded-full grid place-items-center text-white {editing.color === c ? 'ring-4 ring-offset-2 ring-offset-surface' : ''}"
							style="background:{c};--tw-ring-color:{c}55"
							aria-label={c}
							aria-pressed={editing.color === c}
							onclick={() => (editing!.color = c)}>{#if editing.color === c}<Check size={16} />{/if}</button
						>
					{/each}
				</div>
			</fieldset>
			{#if editing.cat}
				<div class="rounded-2xl bg-surface-2 p-3.5">
					<Switch bind:checked={editing.hidden} label={t('cat.hide')} hint={t('cat.hideHint')} />
				</div>
			{/if}
		</form>
	{:else}
		<ul class="divide-y divide-border -mx-1">
			{#each data.categories as c (c.id)}
				<li>
					<button class="w-full flex items-center gap-3 px-1 py-2.5 text-left hover:bg-surface-2/60 rounded-xl" onclick={() => (editing = { cat: c, name: c.name, icon: c.icon, color: c.color, hidden: c.hidden })}>
						<GroupIcon icon={c.icon} color={c.color} size={30} />
						<span class="flex-1 truncate font-medium {c.hidden ? 'text-muted' : ''}">{c.name}</span>
						{#if c.hidden}<span class="tag bg-surface-2 text-muted inline-flex items-center gap-1"><EyeOff size={13} />{t('cat.hidden')}</span>{/if}
					</button>
				</li>
			{/each}
		</ul>
	{/if}

	{#snippet footer()}
		{#if editing}
			{#if editing.cat}<button class="btn-ghost text-danger mr-auto" onclick={remove}><Trash2 size={17} />{t('common.delete')}</button>{/if}
			<button class="btn-primary" form="cat-form" disabled={busy}>{t('common.save')}</button>
		{:else}
			<button class="btn-primary" onclick={() => (editing = { name: '', icon: 'receipt', color: COLORS[(data.categories.length + 4) % COLORS.length], hidden: false })}><Plus size={18} />{t('cat.add')}</button>
		{/if}
	{/snippet}
</Modal>
