<script lang="ts">
	// Changes or deletes one day-to-day spend.
	import { Trash2 } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { changed, data } from '$lib/data.svelte';
	import { amountInputValue, parseAmount } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { privacy } from '$lib/privacy.svelte';
	import { toast } from '$lib/stores.svelte';
	import type { Spend } from '$lib/types';
	import { confirmDialog } from '$lib/ui.svelte';
	import GroupIcon from './GroupIcon.svelte';
	import Modal from './Modal.svelte';

	let { spend, onclose }: { spend: Spend; onclose: () => void } = $props();
	const from = untrack(() => spend);

	let amount = $state(amountInputValue(from.amount));
	let catId = $state(from.category_id);
	let date = $state(from.date);
	let note = $state(from.note ?? '');
	let busy = $state(false);
	// Hidden categories stay pickable for a spend that already uses one.
	const cats = $derived(data.categories.filter((c) => !c.hidden || c.id === from.category_id));

	async function save(e: SubmitEvent) {
		e.preventDefault();
		const paise = parseAmount(amount);
		if (paise === null) return toast(t('item.badAmount'), 'error');
		busy = true;
		try {
			await api.updateSpend(from.id, { date, category_id: catId, amount: paise, note: note.trim() || null });
			changed();
			toast(t('spend.saved'), 'success');
			onclose();
		} catch (err) {
			reportError(err);
		} finally {
			busy = false;
		}
	}

	async function remove() {
		const ok = await confirmDialog({ title: t('spend.deleteTitle'), message: t('spend.deleteConfirm'), confirmLabel: t('common.delete'), danger: true });
		if (!ok) return;
		try {
			await api.deleteSpend(from.id);
			changed();
			onclose();
		} catch (e) {
			reportError(e);
		}
	}
</script>

<Modal title={t('spend.editTitle')} {onclose}>
	<form id="spend-form" class="space-y-4" onsubmit={save}>
		<div class="grid grid-cols-[1fr_auto] gap-3">
			<div>
				<label class="label" for="se-amt">{t('item.amount')}</label>
				<div class="relative">
					<span class="absolute left-4 top-1/2 -translate-y-1/2 text-xl font-semibold text-muted">₹</span>
					<input id="se-amt" class="input h-12 pl-9 text-xl font-semibold tabular-nums" inputmode="decimal" type={privacy.hidden ? 'password' : 'text'} autocomplete="off" bind:value={amount} required />
				</div>
			</div>
			<div>
				<label class="label" for="se-date">{t('spend.date')}</label>
				<input id="se-date" class="input h-12 tabular-nums" type="date" bind:value={date} required />
			</div>
		</div>
		<fieldset>
			<legend class="label">{t('spend.category')}</legend>
			<div class="flex flex-wrap gap-2">
				{#each cats as c (c.id)}
					<button type="button" class="chip h-9 px-2.5 {catId === c.id ? 'chip-on' : ''}" aria-pressed={catId === c.id} onclick={() => (catId = c.id)}>
						<GroupIcon icon={c.icon} color={c.color} size={20} />{c.name}
					</button>
				{/each}
			</div>
		</fieldset>
		<div>
			<label class="label" for="se-note">{t('item.note')}</label>
			<input id="se-note" class="input" bind:value={note} maxlength="200" placeholder={t('spend.notePlaceholder')} />
		</div>
	</form>

	{#snippet footer()}
		<button class="btn-ghost text-danger mr-auto" onclick={remove}><Trash2 size={17} />{t('common.delete')}</button>
		<button class="btn-primary" form="spend-form" disabled={busy}>{t('common.save')}</button>
	{/snippet}
</Modal>
