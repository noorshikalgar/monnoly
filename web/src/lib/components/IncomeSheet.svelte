<script lang="ts">
	// Adds or changes other income: rent received, freelance, interest, a
	// bonus. It comes once, or back every few months, on top of the main
	// income.
	import { Trash2 } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { changed, reloadIncomes } from '$lib/data.svelte';
	import { amountInputValue, parseAmount, thisMonth } from '$lib/format';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
	import { privacy } from '$lib/privacy.svelte';
	import { toast } from '$lib/stores.svelte';
	import type { Income } from '$lib/types';
	import { confirmDialog } from '$lib/ui.svelte';
	import Modal from './Modal.svelte';
	import MonthField from './MonthField.svelte';

	let { edit, onclose }: { edit?: Income; onclose: () => void } = $props();
	const from: Partial<Income> = untrack(() => edit ?? {});

	let name = $state(from.name ?? '');
	let amount = $state(from.amount !== undefined ? amountInputValue(from.amount) : '');
	let every = $state(from.every_months ?? 1);
	let start = $state<string | null>(from.start_month ?? thisMonth());
	let end = $state<string | null>(from.end_month ?? null);
	let note = $state(from.note ?? '');
	let busy = $state(false);

	const EVERY: { n: number; key: MessageKey }[] = [
		{ n: 0, key: 'income.once' },
		{ n: 1, key: 'every.monthly' },
		{ n: 2, key: 'every.two' },
		{ n: 3, key: 'every.quarterly' },
		{ n: 6, key: 'every.six' },
		{ n: 12, key: 'every.yearly' }
	];

	async function save(e: SubmitEvent) {
		e.preventDefault();
		const paise = parseAmount(amount);
		if (paise === null) return toast(t('item.badAmount'), 'error');
		busy = true;
		const body = { name, note: note.trim() || null, amount: paise, every_months: Number(every), start_month: start ?? thisMonth(), end_month: Number(every) === 0 ? null : end };
		try {
			if (edit) await api.updateIncome(edit.id, body);
			else await api.createIncome(body);
			await reloadIncomes();
			changed();
			toast(t(edit ? 'income.saved' : 'income.added'), 'success');
			onclose();
		} catch (err) {
			reportError(err);
		} finally {
			busy = false;
		}
	}

	async function remove() {
		if (!edit) return;
		const ok = await confirmDialog({ title: t('income.deleteTitle'), message: t('income.deleteConfirm', { name: edit.name }), confirmLabel: t('common.delete'), danger: true });
		if (!ok) return;
		try {
			await api.deleteIncome(edit.id);
			await reloadIncomes();
			changed();
			onclose();
		} catch (e) {
			reportError(e);
		}
	}
</script>

<Modal title={edit ? edit.name : t('income.addTitle')} {onclose}>
	<form id="income-form" class="space-y-4" onsubmit={save}>
		<div>
			<label class="label" for="i-name">{t('item.name')}</label>
			<!-- svelte-ignore a11y_autofocus -->
			<input id="i-name" class="input" bind:value={name} maxlength="60" required placeholder={t('income.namePlaceholder')} autofocus={!name} />
		</div>
		<div>
			<label class="label" for="i-amt">{t('item.amount')}</label>
			<div class="relative">
				<span class="absolute left-4 top-1/2 -translate-y-1/2 text-xl font-semibold text-muted">₹</span>
				<input id="i-amt" class="input h-12 pl-9 text-xl font-semibold tabular-nums" inputmode="decimal" type={privacy.hidden ? 'password' : 'text'} autocomplete="off" bind:value={amount} placeholder="0" required />
			</div>
		</div>
		<div>
			<label class="label" for="i-every">{t('income.comes')}</label>
			<select id="i-every" class="input" bind:value={every}>
				{#each EVERY as e (e.n)}<option value={e.n}>{t(e.key)}</option>{/each}
			</select>
		</div>
		<div class="grid sm:grid-cols-2 gap-3">
			<MonthField id="i-start" label={Number(every) === 0 ? t('income.month') : t('regular.start')} bind:value={start} />
			{#if Number(every) !== 0}
				<MonthField id="i-end" label={t('regular.end')} bind:value={end} allowEmpty emptyLabel={t('regular.noEnd')} />
			{/if}
		</div>
		<div>
			<label class="label" for="i-note">{t('item.note')}</label>
			<input id="i-note" class="input" bind:value={note} maxlength="200" />
		</div>
	</form>

	{#snippet footer()}
		{#if edit}<button class="btn-ghost text-danger mr-auto" onclick={remove}><Trash2 size={17} />{t('common.delete')}</button>{/if}
		<button class="btn-primary" form="income-form" disabled={busy}>{edit ? t('common.save') : t('income.addButton')}</button>
	{/snippet}
</Modal>
