<script lang="ts">
	// Monnoly brand mark: a month page with a tick and a coin on a plum tile, plus the
	// wordmark. The shapes match static/icons/icon.svg and scripts/make-icons.py.
	let {
		size = 32,
		wordmark = false,
		class: className = ''
	}: { size?: number; wordmark?: boolean; class?: string } = $props();
</script>

<span class="inline-flex items-center gap-2.5 {className}">
	<svg width={size} height={size} viewBox="0 0 64 64" aria-hidden={wordmark} role={wordmark ? undefined : 'img'} aria-label={wordmark ? undefined : 'Monnoly'}>
		<rect width="64" height="64" rx="15" fill="#6D28D9" />
		<rect x="11" y="15" width="32" height="32" rx="5" fill="#C4B5FD" />
		<rect x="11" y="23" width="32" height="24" rx="5" fill="#F5F3FF" />
		<rect x="11" y="23" width="32" height="8" fill="#F5F3FF" />
		<path d="M20 11V18M34 11V18" stroke="#DDD6FE" stroke-width="3.2" stroke-linecap="round" />
		<path d="M18 33L23 38L31 29" fill="none" stroke="#6D28D9" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round" />
		<circle cx="44" cy="44" r="13.5" fill="#6D28D9" />
		<circle cx="44" cy="44" r="11" fill="#FDE68A" />
		<circle cx="44" cy="44" r="6.5" fill="none" stroke="#E0B243" stroke-width="2.4" />
	</svg>
	{#if wordmark}
		<span translate="no" class="font-bold tracking-[-0.03em] text-text leading-none" style="font-size:{Math.round(size * 0.66)}px">Monnoly</span>
	{/if}
</span>
