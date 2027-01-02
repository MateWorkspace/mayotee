<script lang="ts">
	/**
	 * A search field that reports after the typist pauses.
	 *
	 * The debounce lives here so every table filters the same way: no Apply button,
	 * no request per keystroke, and one place to tune the delay.
	 */
	import { onMount } from 'svelte';
	import { Search, X } from 'lucide-svelte';
	import { debounce } from '#lib/utils/debounce';

	interface SearchProps {
		id: string;
		name: string;
		label: string;
		placeholder?: string;
		/** The value the URL is applying. */
		value?: string;
		/** Milliseconds of quiet before `on_search` fires. */
		delay?: number;
		on_search: (value: string) => void;
	}

	let {
		id,
		name,
		label,
		placeholder = 'Type something',
		value = '',
		delay = 300,
		on_search
	}: SearchProps = $props();

	let field = $state<HTMLInputElement | null>(null);
	let pending = $state<ReturnType<typeof debounce<string>> | null>(null);

	/**
	 * The text in the field.
	 *
	 * The input is the source of truth while the typist is in it. The URL value is
	 * only copied in when it changes for a reason other than our own search — a
	 * Reset, the Back button, a filter chip.
	 */
	let draft = $state<string | null>(null);
	// Falls back to the URL until the typist touches the field.
	const shown = $derived(draft ?? value);

	/**
	 * The value we last asked the page to apply.
	 *
	 * When the navigation completes, `value` comes back equal to this, and that echo
	 * must not be mistaken for an external change: doing so would rewrite
	 * `input.value` mid-word, which drops the caret to the start and eats the next
	 * keystrokes.
	 */
	let requested = '';

	$effect(() => {
		if (value !== requested) {
			// Somebody else moved the URL, so follow it and abandon the draft.
			draft = null;
			requested = value;
		}
	});

	function search(term: string): void {
		requested = term;
		on_search(term);
	}

	// Rebuilt when the handler or the delay changes, so neither is frozen at mount.
	$effect(() => {
		const instance = debounce<string>((next) => search(next.trim()), delay);
		pending = instance;
		return () => instance.cancel();
	});

	// A pending timer must not fire after the component is gone.
	onMount(() => () => pending?.cancel());

	/**
	 * Type into the field.
	 *
	 * The value is written to the element by hand rather than by a `value={…}`
	 * binding, because a binding re-assigns on every render and a focused input
	 * loses its caret when that happens mid-typing.
	 */
	function typeInto(event: Event): void {
		draft = (event.currentTarget as HTMLInputElement).value;
		pending?.schedule(draft);
	}

	function clear(): void {
		field?.focus();
		draft = '';
		pending?.cancel();
		search('');
	}
</script>

<div class="flex flex-col gap-1.5">
	<label for={id} class="text-[0.75rem] font-medium text-muted">{label}</label>

	<span class="relative inline-flex w-full items-center">
		<input
			bind:this={field}
			{id}
			{name}
			type="search"
			value={shown}
			{placeholder}
			oninput={typeInto}
			onkeydown={(event) => {
				// Enter applies immediately; the debounce is a convenience, not a gate.
				if (event.key === 'Enter') {
					pending?.cancel();
					search(shown.trim());
				}
			}}
			class="search-input control-sm w-full rounded-[var(--radius-control)] border border-line-strong
				bg-raised pr-9 pl-3 text-[0.8125rem] text-ink transition-colors duration-150
				placeholder:text-muted hover:border-accent
				focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
		/>

		{#if shown !== ''}
			<button
				type="button"
				aria-label="Clear search"
				class="absolute right-2 inline-flex h-6 w-6 items-center justify-center rounded
					text-muted transition-colors duration-150 hover:bg-hover hover:text-ink
					focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
				onclick={clear}
			>
				<X size={14} strokeWidth={2} />
			</button>
		{:else}
			<Search
				size={15}
				strokeWidth={1.9}
				aria-hidden="true"
				class="pointer-events-none absolute right-3 text-muted"
			/>
		{/if}
	</span>
</div>

<style>
	/*
	 * `input[type=search]` draws its own clear button in Chrome and Safari. Ours
	 * below the field is focusable, has a label, and is the only one worth having.
	 */
	.search-input::-webkit-search-cancel-button,
	.search-input::-webkit-search-decoration {
		-webkit-appearance: none;
		appearance: none;
	}
</style>
