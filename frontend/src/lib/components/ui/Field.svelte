<script module lang="ts">
	/**
	 * Whether a field has already taken focus for the current validation pass.
	 *
	 * A blocked submit fires `invalid` on every failing control in document order,
	 * and each handler runs. Focusing in each one would leave the caret on the last
	 * failing field, so the first failure claims focus and the rest defer.
	 *
	 * The claim is released on a timer rather than a microtask: the browser empties
	 * the microtask queue between event listeners, so a promise-based reset would
	 * clear between two `invalid` events of the same submit. A macrotask runs only
	 * once the whole dispatch has finished.
	 */
	let focusClaimed = false;

	function claimFocus(): boolean {
		if (focusClaimed) {
			return false;
		}
		focusClaimed = true;
		setTimeout(() => {
			focusClaimed = false;
		}, 0);
		return true;
	}
</script>

<script lang="ts">
	/**
	 * A labelled input, or a textarea when `multiline` is set.
	 *
	 * The error is announced, not just coloured: an outline alone would fail anyone
	 * who cannot see red. A required field carries both a visible asterisk and
	 * `aria-required`, so the rule is never colour-only either.
	 *
	 * A field that knows its own rule checks itself as the user types. The rule is
	 * evaluated on every keystroke, but the verdict waits for a short pause, so
	 * someone halfway through `@PastiPAS123` is not told their password lacks a
	 * digit they were about to type. The pause only governs the *first* appearance:
	 * once a message is on screen it updates immediately, because a stale sentence
	 * while the field changes is worse than no sentence.
	 *
	 * This is a courtesy, not a control. `Mayotee` validates every write and
	 * answers with the same sentence; blocking here only saves a round trip.
	 */
	import type { HTMLInputAttributes } from 'svelte/elements';

	type Rule = (value: string) => string | null;

	interface FieldProps {
		/** Element id; defaults to `field-<name>`. Set it when a name repeats. */
		id?: string;
		label: string;
		name: string;
		type?: HTMLInputAttributes['type'];
		value?: string;
		placeholder?: string;
		autocomplete?: HTMLInputAttributes['autocomplete'];
		required?: boolean;
		disabled?: boolean;
		hint?: string;
		/** A message the server produced; shown until the field is edited. */
		error?: string | null;
		/**
		 * A rule from `lib/utils/validation.ts`. Returns the first failure as a
		 * sentence, or `null`. Supplying it also makes the field block submission
		 * through the browser's own constraint validation.
		 */
		validate?: Rule;
		/** Milliseconds of quiet before a first message appears. */
		delay?: number;
		/**
		 * Reports every keystroke.
		 *
		 * For a field whose value the page must read while it is being typed — a
		 * phone number that has to be joined with a country on submit. Without it the
		 * page only sees what the browser will send, not what the form is building.
		 */
		on_input?: (value: string) => void;
		/** Render a textarea instead of an input. */
		multiline?: boolean;
		/** Visible rows for a multiline field. */
		rows?: number;
	}

	let {
		id,
		label,
		name,
		type = 'text',
		value = '',
		placeholder,
		autocomplete,
		required = false,
		disabled = false,
		hint,
		error = null,
		validate,
		delay = 150,
		on_input: report,
		multiline = false,
		rows = 4
	}: FieldProps = $props();

	const fieldId = $derived(id ?? `field-${name}`);

	/** What the user last typed. The prop is only the starting value. */
	let typed = $state<string | null>(null);
	const current = $derived(typed ?? value);

	/**
	 * The failure right now, whether or not it has been shown.
	 *
	 * A field with a rule uses the rule; a required field without one still has to
	 * say something when it is empty, so it falls back to a plain sentence.
	 */
	const failure = $derived(
		validate ? validate(current) : required && current.trim() === '' ? 'required' : null
	);

	/** Whether the message has been shown. The border follows the message. */
	let revealed = $state(false);
	let timer: ReturnType<typeof setTimeout> | null = null;

	function clearTimer(): void {
		if (timer !== null) {
			clearTimeout(timer);
			timer = null;
		}
	}

	/** Show a new failure after the pause; drop a passed one at once. */
	function settle(): void {
		if (failure === null) {
			revealed = false;
			clearTimer();
			return;
		}
		if (revealed) {
			// Already showing, so the sentence tracks the field with no delay.
			return;
		}
		clearTimer();
		timer = setTimeout(() => {
			timer = null;
			revealed = true;
		}, delay);
	}

	function handle_input(event: Event): void {
		const next = (event.currentTarget as HTMLInputElement).value;
		typed = next;
		report?.(next);
		settle();
	}

	function onblur(): void {
		// Leaving the field is a deliberate stop, so no pause.
		clearTimer();
		revealed = failure !== null;
	}

	/**
	 * Keep the browser's constraint validation in step with the rule.
	 *
	 * This is what makes a failing field block its form: `setCustomValidity` puts
	 * the message into the element's own validity state, so the native gate refuses
	 * the submit while the rule is broken and allows it once the value is fixed.
	 */
	let element = $state<HTMLInputElement | HTMLTextAreaElement | null>(null);
	$effect(() => {
		const message = failure;
		element?.setCustomValidity(message ?? '');
	});

	/** A blocked submit is the moment to reveal every message at once. */
	function oninvalid(event: Event): void {
		/*
		 * Suppress the native bubble; the sentence below the field says the same
		 * thing in the form's own voice. The bubble must not be replaced by silence,
		 * though: `preventDefault` also cancels the browser's own "focus the first
		 * invalid field" step, so the field is focused here instead.
		 */
		event.preventDefault();
		clearTimer();
		revealed = true;
		// The first failing field takes focus, so the caret lands where the form starts.
		if (claimFocus()) {
			(event.currentTarget as HTMLInputElement).focus({ preventScroll: true });
			(event.currentTarget as HTMLInputElement).scrollIntoView({
				block: 'center',
				behavior: 'smooth'
			});
		}
	}

	// A blocked field must announce itself, and the message replaces the hint.
	const shown = $derived(error ?? (revealed ? failure : null));
	const canSpeak = $derived(Boolean(hint || error || validate || required));
	const describedBy = $derived(
		[shown ? `${fieldId}-error` : null, hint && !shown ? `${fieldId}-hint` : null]
			.filter(Boolean)
			.join(' ') || undefined
	);

	/*
	 * One geometry for every control in a form, so a row never shows two heights.
	 *
	 * The border colour is a single slot, swapped rather than extended: Tailwind's
	 * utilities carry equal specificity, so `border-line-strong border-danger` would
	 * resolve to whichever the stylesheet happens to emit last, and the error edge
	 * silently stayed grey.
	 */
	const INPUT =
		'w-full rounded-[var(--radius-control)] border bg-raised px-3 text-sm ' +
		'text-ink transition-colors duration-150 placeholder:text-muted ' +
		'disabled:cursor-not-allowed disabled:bg-sunken disabled:opacity-60';
	const EDGE = $derived(shown ? 'border-danger' : 'border-line-strong hover:border-accent');
</script>

<div class="flex flex-col gap-1.5">
	<label for={fieldId} class="text-[0.8125rem] font-medium text-ink-soft">
		{label}
		{#if required}
			<span class="text-danger" aria-hidden="true">*</span>
		{/if}
	</label>

	{#if multiline}
		<textarea
			bind:this={element}
			id={fieldId}
			{name}
			{placeholder}
			{required}
			{disabled}
			{rows}
			{value}
			aria-invalid={shown ? 'true' : undefined}
			aria-describedby={describedBy}
			aria-required={required ? 'true' : undefined}
			oninput={handle_input}
			{onblur}
			{oninvalid}
			class="{INPUT} resize-y py-2.5 leading-6 {EDGE}"></textarea>
	{:else}
		<input
			bind:this={element}
			id={fieldId}
			{name}
			{type}
			{placeholder}
			{autocomplete}
			{required}
			{disabled}
			{value}
			aria-invalid={shown ? 'true' : undefined}
			aria-describedby={describedBy}
			aria-required={required ? 'true' : undefined}
			oninput={handle_input}
			{onblur}
			{oninvalid}
			class="{INPUT} control-md {EDGE}"
		/>
	{/if}

	{#if canSpeak}
		{#if shown || hint}
			<!--
				The line is reserved only while something is on it.

				It used to be reserved always, so a two-column row held an empty line
				under the shorter field and pushed the next row down for nothing. A
				message appearing now grows the row, which is the moment the reader is
				reading that field anyway.
			-->
			<div class="min-h-[1lh] leading-[1.35]">
				{#if shown}
					<p id="{fieldId}-error" class="text-[0.8125rem] text-danger">{shown}</p>
				{:else if hint}
					<p id="{fieldId}-hint" class="text-[0.8125rem] text-muted">{hint}</p>
				{/if}
			</div>
		{/if}
	{/if}
</div>
