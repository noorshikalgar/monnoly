<script lang="ts">
	// First steps on an empty month: the usual income, then the regulars,
	// picked from common ones so nothing has to be typed from scratch.
	import { Plus, Sparkles } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { changed, data } from '$lib/data.svelte';
	import { parseAmount } from '$lib/format';
	import { privacy } from '$lib/privacy.svelte';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
	import { toast } from '$lib/stores.svelte';
	import type { Regular } from '$lib/types';
	import { ui } from '$lib/ui.svelte';
	import GroupIcon from './GroupIcon.svelte';

	interface Idea {
		key: MessageKey;
		group: string;
		day: number;
		varies?: boolean;
		every?: number;
	}
	// Common monthly commitments in Indian households (rent, EMIs, card
	// bills, SIPs, insurance, school fees, help, maintenance, utilities).
	const IDEAS: Idea[] = [
		{ key: 'idea.rent', group: 'home', day: 1 },
		{ key: 'idea.emi', group: 'cards', day: 5 },
		{ key: 'idea.card', group: 'cards', day: 15, varies: true },
		{ key: 'idea.sip', group: 'savings', day: 7 },
		{ key: 'idea.insurance', group: 'savings', day: 25, every: 12 },
		{ key: 'idea.schoolFees', group: 'home', day: 10, every: 3 },
		{ key: 'idea.help', group: 'home', day: 1 },
		{ key: 'idea.maintenance', group: 'home', day: 5 },
		{ key: 'idea.electricity', group: 'bills', day: 20, varies: true },
		{ key: 'idea.gas', group: 'bills', day: 12, varies: true },
		{ key: 'idea.mobile', group: 'bills', day: 14 },
		{ key: 'idea.subscriptions', group: 'bills', day: 18 }
	];

	let income = $state('');
	let saved = $state(false);

	function pick(idea: Idea) {
		const group = data.groups.find((g) => g.id === idea.group) ?? data.groups[0];
		const preset: Partial<Regular> = {
			name: t(idea.key),
			group_id: group?.id,
			due_day: idea.day,
			varies: idea.varies ?? false,
			every_months: idea.every ?? 1
		};
		ui.regular = { preset };
	}

	async function saveIncome(e: SubmitEvent) {
		e.preventDefault();
		const paise = parseAmount(income);
		if (paise === null) return toast(t('item.badAmount'), 'error');
		try {
			await api.updateSettings({ income: paise });
			saved = true;
			changed();
		} catch (err) {
			reportError(err);
		}
	}
</script>

<section class="card p-5 sm:p-6 space-y-6">
	<div>
		<span class="size-12 rounded-2xl bg-primary-soft text-primary grid place-items-center mb-3"><Sparkles size={24} /></span>
		<h2 class="text-lg font-bold tracking-tight">{t('starter.title')}</h2>
		<p class="text-muted text-sm mt-1 leading-relaxed">{t('starter.body')}</p>
	</div>

	{#if !saved}
		<form class="space-y-2" onsubmit={saveIncome}>
			<label class="label" for="inc">{t('starter.income')}</label>
			<div class="flex gap-2">
				<div class="relative flex-1">
					<span class="absolute left-3.5 top-1/2 -translate-y-1/2 font-semibold text-muted">₹</span>
					<input id="inc" class="input pl-8 tabular-nums" inputmode="decimal" type={privacy.hidden ? 'password' : 'text'} bind:value={income} placeholder="1,20,000" />
				</div>
				<button class="btn-primary h-11">{t('common.save')}</button>
			</div>
			<p class="text-xs text-muted">{t('starter.incomeHint')}</p>
		</form>
	{/if}

	<div>
		<div class="label">{t('starter.pick')}</div>
		<div class="flex flex-wrap gap-2">
			{#each IDEAS as idea (idea.key)}
				{@const g = data.groups.find((x) => x.id === idea.group)}
				<button class="chip h-9 px-2.5" onclick={() => pick(idea)}>
					{#if g}<GroupIcon icon={g.icon} color={g.color} size={20} />{/if}{t(idea.key)}
				</button>
			{/each}
			<button class="chip h-9 px-3 text-primary" onclick={() => (ui.regular = {})}><Plus size={16} />{t('starter.other')}</button>
		</div>
	</div>
</section>
