<script lang="ts">
	import { iconFor } from '$lib/icons';

	let { icon, color, size = 32 }: { icon: string; color: string; size?: number } = $props();
	const Icon = $derived(iconFor(icon));
</script>

<span
	class="shrink-0 grid place-items-center rounded-[30%]"
	style="width:{size}px;height:{size}px;color:{color};background:color-mix(in srgb, {color} 14%, transparent)"
	aria-hidden="true"
>
	<Icon size={Math.round(size * 0.55)} />
</span>
