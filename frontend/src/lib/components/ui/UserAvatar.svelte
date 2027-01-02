<script lang="ts">
	/**
	 * A person's picture, or their initials when there is none.
	 *
	 * The URL comes back presigned and short-lived, so it is never persisted: a
	 * stored one becomes a broken image with no explanation. A load failure falls
	 * back to initials for the same reason — a broken avatar should not look like a
	 * broken page.
	 */

	let {
		user,
		src = null,
		size = 'md'
	}: {
		user: { name: string };
		src?: string | null;
		/** `sm` in the header, `lg` on the account page. */
		size?: 'sm' | 'md' | 'lg';
	} = $props();

	const SIZES = {
		sm: 'h-7 w-7 text-[0.6875rem]',
		md: 'h-9 w-9 text-[0.75rem]',
		lg: 'h-24 w-24 text-2xl'
	} as const;

	const initials = $derived(
		user.name
			.split(/\s+/)
			.slice(0, 2)
			.map((part) => part[0]?.toUpperCase() ?? '')
			.join('')
	);

	// Tracked per URL, so a new picture is attempted even after the old one failed.
	let failed = $state<string | null>(null);
	const showImage = $derived(src !== null && src !== '' && failed !== src);
</script>

<span
	class="flex shrink-0 items-center justify-center overflow-hidden rounded-full
		bg-accent-soft font-semibold text-ink {SIZES[size]}"
	aria-hidden="true"
>
	{#if showImage}
		<img {src} alt="" class="h-full w-full object-cover" onerror={() => (failed = src ?? null)} />
	{:else}
		{initials}
	{/if}
</span>
