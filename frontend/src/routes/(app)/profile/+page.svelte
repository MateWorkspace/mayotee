<script lang="ts">
	/**
	 * My account.
	 *
	 * One card: the picture, the name, the role, and the credential fields beside
	 * them. Everything on it belongs to the signed-in person, so there is nothing to
	 * filter, page, or search — the page is a form, not a list.
	 */
	import { tick } from 'svelte';
	import { enhance } from '$app/forms';
	import { invalidateAll } from '$app/navigation';
	import {
		Camera,
		CircleCheck,
		CircleX,
		KeyRound,
		LoaderCircle,
		Lock,
		Pencil,
		Trash2,
		Upload
	} from 'lucide-svelte';
	import PageHeader from '#lib/components/ui/PageHeader.svelte';
	import Badge from '#lib/components/ui/Badge.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import Field from '#lib/components/ui/Field.svelte';
	import UserAvatar from '#lib/components/ui/UserAvatar.svelte';
	import ImageCrop from './_components/AvatarCrop.svelte';
	import Modal from '#lib/components/dialog/Modal.svelte';
	import { toasts } from '#lib/stores/toast.svelte';
	import { breadcrumb_for } from '#lib/utils/nav';
	import {
		bio as bioRule,
		email as emailRule,
		otp as otpRule,
		password as passwordRule,
		user_name,
		username as usernameRule
	} from '#lib/utils/validation';
	import type { EmailVerificationChallengeResponse } from '#lib/server/domain/contracts/api/profile/email-verify';
	import type { ActionData, PageData } from './$types';

	let { data, form }: { data: PageData; form: ActionData } = $props();

	const trail = breadcrumb_for('/profile', 'My account');
	const account = $derived(data.account);

	let editing = $state(false);
	let changingPassword = $state(false);
	let busy = $state(false);

	/*
	 * Email verification lives beside the account form because it belongs to one
	 * address on one record. The challenge is kept while the dialog is closed so
	 * reopening it does not send another code.
	 */
	let verifyingEmail = $state(false);
	let challenge = $state<EmailVerificationChallengeResponse | null>(null);
	let resendAt = $state(0);
	let clockNow = $state(Date.now());

	const resendRemaining = $derived(
		challenge === null ? 0 : Math.max(0, Math.ceil((resendAt - clockNow) / 1000))
	);
	const expiresRemaining = $derived(
		challenge === null
			? 0
			: Math.max(0, Math.ceil((Date.parse(challenge.expires_at) - clockNow) / 1000))
	);

	$effect(() => {
		if (!verifyingEmail) {
			return;
		}
		const timer = setInterval(() => (clockNow = Date.now()), 1000);
		return () => clearInterval(timer);
	});

	/**
	 * The picture dialog is a sequence, so it is modelled as one.
	 *
	 * `choose` offers the three ways in, `camera` is the live preview, `adjust` is
	 * the crop, and `remove` is the confirmation. A set of booleans would let two
	 * steps be true at once, which is exactly the bug a state machine prevents.
	 */
	type PictureStep = 'choose' | 'camera' | 'adjust' | 'remove';
	let pictureStep = $state<PictureStep | null>(null);

	/** The picture being adjusted, as a local object URL. */
	let source = $state<string | null>(null);
	/** The cropped result, ready to upload. */
	let cropped = $state<Blob | null>(null);
	/** The crop step's confirm, published because its button lives in the footer. */
	let cropConfirm = $state<(() => void) | null>(null);

	let stream = $state<MediaStream | null>(null);
	let video = $state<HTMLVideoElement | null>(null);
	let cameraFailure = $state<string | null>(null);

	/*
	 * Raise a toast for each action result, keyed on the form object so this runs
	 * once per submission rather than once per read.
	 */
	let announced: ActionData = null;
	$effect(() => {
		if (form === null || form === announced) {
			return;
		}
		announced = form;
		if (form?.error) {
			toasts.error(form.error);
		} else if (form?.challenge) {
			challenge = form.challenge;
			resendAt = Date.now() + form.challenge.resend_after_seconds * 1000;
			clockNow = Date.now();
			verifyingEmail = true;
		} else if (form?.message) {
			toasts.success(form.message);
		}
	});

	/*
	 * The chosen file is shown from a local object URL, so the picture appears
	 * before anything is uploaded. The URL is revoked when it is replaced or the
	 * dialog closes, because an object URL pins the file in memory.
	 */
	/** Release the object URL and stop any camera that is still running. */
	function release(): void {
		if (source !== null) {
			URL.revokeObjectURL(source);
			source = null;
		}
		stopCamera();
		cropped = null;
		cameraFailure = null;
	}

	function openPicture(): void {
		release();
		pictureStep = 'choose';
	}

	function closePicture(): void {
		if (busy) {
			return;
		}
		release();
		pictureStep = null;
	}

	function stopCamera(): void {
		stream?.getTracks().forEach((track) => track.stop());
		stream = null;
		if (video !== null) {
			video.srcObject = null;
		}
	}

	/** Take a chosen file to the crop step. */
	function accept(file: File | null | undefined): void {
		if (!file || file.size === 0) {
			return;
		}
		if (file.size > 5 * 1024 * 1024) {
			cameraFailure = 'Use a picture up to 5 MB.';
			return;
		}

		if (source !== null) {
			URL.revokeObjectURL(source);
		}
		source = URL.createObjectURL(file);
		cameraFailure = null;
		pictureStep = 'adjust';
	}

	function onfile(event: Event): void {
		const input = event.currentTarget as HTMLInputElement;
		accept(input.files?.[0]);
		// Clearing lets the same file be chosen twice in a row.
		input.value = '';
	}

	/**
	 * Open the camera, or fall back to the platform's camera app.
	 *
	 * A device without `getUserMedia`, or one where permission is refused, still has
	 * a camera the OS can drive — so the fallback is not a failure, it is a different
	 * route. Only when neither exists does the step say so.
	 */
	async function openCamera(): Promise<void> {
		pictureStep = 'camera';
		cameraFailure = null;

		if (!navigator.mediaDevices?.getUserMedia) {
			pictureStep = 'choose';
			cameraFailure = 'This device cannot open a camera from the browser. Use Upload instead.';
			return;
		}

		try {
			stopCamera();
			stream = await navigator.mediaDevices.getUserMedia({
				video: { facingMode: 'user' },
				audio: false
			});

			// The element only exists once the step has rendered.
			await tick();
			if (video !== null) {
				video.srcObject = stream;
				await video.play().catch(() => undefined);
			}
		} catch {
			stopCamera();
			pictureStep = 'choose';
			cameraFailure = 'Camera permission was refused. Use Upload instead.';
		}
	}

	/** Draw the current frame and hand it to the crop step. */
	function capture(): void {
		if (video === null || video.videoWidth === 0) {
			cameraFailure = 'The camera is not ready yet. Try again in a moment.';
			return;
		}

		const side = Math.min(video.videoWidth, video.videoHeight);
		const canvas = document.createElement('canvas');
		canvas.width = side;
		canvas.height = side;
		const context = canvas.getContext('2d');
		if (context === null) {
			cameraFailure = 'The picture could not be processed.';
			return;
		}

		// Centre crop, so the frame arrives square and the adjust step starts neutral.
		context.drawImage(
			video,
			(video.videoWidth - side) / 2,
			(video.videoHeight - side) / 2,
			side,
			side,
			0,
			0,
			side,
			side
		);

		canvas.toBlob(
			(blob) => {
				if (blob === null) {
					cameraFailure = 'The picture could not be processed.';
					return;
				}
				stopCamera();
				if (source !== null) {
					URL.revokeObjectURL(source);
				}
				source = URL.createObjectURL(blob);
				pictureStep = 'adjust';
			},
			'image/jpeg',
			0.9
		);
	}

	/** The crop step chose a square; keep it and settle the dialog's form. */
	function oncropped(blob: Blob): void {
		cropped = blob;
		releaseSource();
	}

	/** Only the object URL goes; the cropped blob is the result. */
	function releaseSource(): void {
		if (source !== null) {
			URL.revokeObjectURL(source);
			source = null;
		}
		stopCamera();
	}

	/**
	 * Feed the cropped blob into the hidden file input.
	 *
	 * A file input's `files` cannot be assigned directly, and there is no binding
	 * that produces a `File` from a `Blob`. `DataTransfer` is the only supported way
	 * to build a `FileList`, which is why this exists at all.
	 */
	let avatarInput = $state<HTMLInputElement | null>(null);

	$effect(() => {
		const blob = cropped;

		if (avatarInput === null) {
			return;
		}
		if (blob === null) {
			avatarInput.value = '';
			return;
		}

		const transfer = new DataTransfer();
		transfer.items.add(new File([blob], 'avatar.jpg', { type: 'image/jpeg' }));
		avatarInput.files = transfer.files;
	});

	// A camera left running after the dialog closes is a visible failure.
	$effect(() => () => {
		releaseSource();
	});

	/** Submit through an enhanced action, then settle the modal. */
	function submit(onDone: () => void) {
		busy = true;
		return async ({
			result,
			update
		}: {
			result: { type: string };
			update: () => Promise<void>;
		}) => {
			await update();
			busy = false;
			if (result.type === 'success') {
				onDone();
				await invalidateAll();
			}
		};
	}

	/** A `m:ss` clock for the expiry and resend countdowns. */
	function clock(seconds: number): string {
		const minutes = Math.floor(seconds / 60);
		return `${minutes}:${String(seconds % 60).padStart(2, '0')}`;
	}

	/**
	 * Reopen a live challenge without wasting a send.
	 *
	 * The form still submits when there is no challenge, which is how the first
	 * click requests the code.
	 */
	function reopenOrSend(event: MouseEvent): void {
		if (challenge !== null && expiresRemaining > 0) {
			event.preventDefault();
			verifyingEmail = true;
			clockNow = Date.now();
		}
	}

	function closeVerification(): void {
		if (!busy) {
			verifyingEmail = false;
		}
	}

	function finishVerification(): void {
		verifyingEmail = false;
		challenge = null;
	}
</script>

<svelte:head>
	<title>My account · Mayotee</title>
</svelte:head>

<PageHeader
	breadcrumbs={trail}
	title="My account"
	description="The details on your own record, and how you sign in."
/>

<section
	class="rounded-[var(--radius-card)] border border-line bg-raised shadow-card"
	aria-labelledby="account-heading"
>
	<div class="flex flex-col gap-6 border-b border-line p-5 sm:flex-row sm:items-start sm:p-6">
		<div class="relative shrink-0 self-center sm:self-start">
			<UserAvatar user={data.session.user} src={account.avatar_url} size="lg" />

			<button
				type="button"
				aria-label="Change picture"
				title="Change picture"
				class="absolute right-0 bottom-0 inline-flex h-8 w-8 items-center justify-center
					rounded-full border border-line bg-raised text-ink-soft shadow-card
					transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-offset-2
					focus-visible:outline-focus control-hover:bg-hover control-hover:text-ink"
				onclick={openPicture}
			>
				<Camera size={15} strokeWidth={1.9} />
			</button>
		</div>

		<div class="min-w-0 flex-1">
			<h2 id="account-heading" class="account-name text-[1.125rem] font-semibold text-ink">
				{account.name}
			</h2>
			<div class="mt-2">
				<Badge tone="accent">{data.session.user.role_name}</Badge>
			</div>
			<p class="mt-3 max-w-prose text-[0.8125rem] leading-6 text-muted">
				{account.bio === '' ? 'No bio yet.' : account.bio}
			</p>
		</div>

		<div class="flex flex-wrap items-center gap-2 sm:shrink-0 sm:self-start">
			<Button variant="secondary" onclick={() => (editing = true)}>
				<Pencil size={15} strokeWidth={2} />
				Edit profile
			</Button>
			<Button variant="secondary" onclick={() => (changingPassword = true)}>
				<Lock size={15} strokeWidth={2} />
				Change password
			</Button>
			<Button variant="secondary" href="/profile/api-keys">
				<KeyRound size={15} strokeWidth={2} />
				API key
			</Button>
		</div>
	</div>

	<div class="p-5 sm:p-6">
		<dl
			class="account-detail detail-list grid max-w-2xl grid-cols-[minmax(0,1fr)] text-[0.8125rem] sm:grid-cols-[max-content_minmax(0,1fr)]"
		>
			<dt class="text-muted">Name</dt>
			<dd class="text-ink">{account.name}</dd>

			<dt class="text-muted">Username</dt>
			<dd class="text-ink">{account.credentials?.username ?? 'None'}</dd>

			<dt class="text-muted">Email</dt>
			<dd class="flex flex-wrap items-center gap-2">
				{#if account.credentials?.email}
					<span class="text-ink">{account.credentials.email}</span>
					<span
						class="inline-flex"
						title={account.credentials.is_email_verified
							? 'Email address verified'
							: 'Email address not verified'}
						aria-label={account.credentials.is_email_verified
							? 'Email address verified'
							: 'Email address not verified'}
					>
						{#if account.credentials.is_email_verified}
							<CircleCheck size={16} strokeWidth={2} class="text-success" aria-hidden="true" />
						{:else}
							<CircleX size={16} strokeWidth={2} class="text-danger" aria-hidden="true" />
						{/if}
					</span>
					{#if !account.credentials.is_email_verified}
						<form
							method="POST"
							action="?/sendEmailVerification"
							use:enhance={() => submit(() => {})}
						>
							<button
								type="submit"
								disabled={busy}
								onclick={reopenOrSend}
								class="inline-flex items-center gap-1.5 text-[0.8125rem] font-medium
									text-accent transition-colors duration-150 hover:text-brand
									focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus
									disabled:pointer-events-none disabled:opacity-50"
							>
								{#if busy}
									<LoaderCircle size={14} strokeWidth={2} class="animate-spin" aria-hidden="true" />
									Sending…
								{:else}
									Verify
								{/if}
							</button>
						</form>
					{/if}
				{:else}
					<span class="text-muted">None</span>
					<span class="inline-flex" title="No email address" aria-label="No email address">
						<CircleX size={16} strokeWidth={2} class="text-muted" aria-hidden="true" />
					</span>
				{/if}
			</dd>

			<dt class="text-muted">Role</dt>
			<dd class="text-ink-soft">{data.session.user.role_name}</dd>
		</dl>
	</div>
</section>

<!-- Edit profile -->
<Modal open={editing} title="Edit profile" size="md" onclose={() => (editing = false)}>
	<!-- Mounted only while open: `Field` remembers a revealed error, so a closed
	     form would reopen already red. -->
	{#if editing}
		<form
			id="edit-account"
			method="POST"
			action="?/update"
			use:enhance={() => submit(() => (editing = false))}
			class="grid gap-4 sm:grid-cols-2"
		>
			<Field
				id="account-name"
				label="Name"
				name="name"
				value={account.name}
				required
				validate={user_name}
				hint="3-100 characters"
				disabled={busy}
			/>
			<Field
				id="account-username"
				label="Username"
				name="username"
				value={account.credentials?.username ?? ''}
				autocomplete="username"
				required
				validate={usernameRule}
				hint="3-32 characters, no space"
				disabled={busy}
			/>
			<Field
				id="account-email"
				label="Email"
				name="email"
				type="email"
				value={account.credentials?.email ?? ''}
				autocomplete="email"
				validate={emailRule}
				hint="Empty to remove"
				disabled={busy}
			/>
			<div class="sm:col-span-2">
				<Field
					id="account-bio"
					label="Bio"
					name="bio"
					value={account.bio}
					multiline
					validate={bioRule}
					hint="Optional."
					disabled={busy}
				/>
			</div>
		</form>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (editing = false)}>Cancel</Button>
		<Button variant="primary" type="submit" form="edit-account" disabled={busy}>
			{busy ? 'Saving…' : 'Save changes'}
		</Button>
	{/snippet}
</Modal>

<!-- Change password -->
<Modal
	open={changingPassword}
	title="Change password"
	size="sm"
	onclose={() => (changingPassword = false)}
>
	{#if changingPassword}
		<form
			id="change-password"
			method="POST"
			action="?/password"
			use:enhance={() => submit(() => (changingPassword = false))}
			class="grid gap-4"
		>
			<Field
				id="current-password"
				label="Current password"
				name="current_password"
				type="password"
				autocomplete="current-password"
				required
				hint="Enter the old password"
				disabled={busy}
			/>
			<Field
				id="new-password"
				label="New password"
				name="new_password"
				type="password"
				autocomplete="new-password"
				required
				validate={passwordRule}
				hint="8-72 characters, contains upper and lower case, a digit, and a symbol"
				disabled={busy}
			/>
			<Field
				id="confirm-password"
				label="Repeat new password"
				name="confirmation"
				type="password"
				autocomplete="new-password"
				required
				disabled={busy}
			/>
		</form>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (changingPassword = false)}>Cancel</Button>
		<Button variant="primary" type="submit" form="change-password" disabled={busy}>
			{busy ? 'Saving…' : 'Change password'}
		</Button>
	{/snippet}
</Modal>

<!-- Change picture -->
<Modal open={pictureStep !== null} title="Change picture" size="sm" onclose={closePicture}>
	{#if pictureStep === 'choose'}
		<!--
			Three ways in, in one row: upload, camera, and delete when there is
			something to delete. Delete is absent for an account with no picture, so
			the row never offers an action that would do nothing.
		-->
		<div class="flex flex-col gap-4">
			<!--
				The picture as it stands, so the three actions read against something.
				The presigned URL from the layout is short-lived, so it is used as given
				and never cached; without an avatar the initials stand in.
			-->
			<div class="flex justify-center">
				<UserAvatar user={data.session.user} src={account.avatar_url} size="lg" />
			</div>

			<div class="flex items-start justify-center gap-3">
				<label
					for="avatar-upload"
					class="flex flex-1 cursor-pointer flex-col items-center gap-2 rounded-[var(--radius-card)]
						border border-line-strong bg-raised px-3 py-4 text-[0.8125rem] text-ink-soft
						transition-colors duration-150 focus-within:outline-2 focus-within:outline-offset-2
						focus-within:outline-focus control-hover:bg-hover control-hover:text-ink"
				>
					<Upload size={18} strokeWidth={1.9} />
					Upload
				</label>
				<input
					id="avatar-upload"
					type="file"
					accept="image/jpeg,image/png"
					class="sr-only"
					onchange={onfile}
				/>

				<button
					type="button"
					class="flex flex-1 flex-col items-center gap-2 rounded-[var(--radius-card)]
						border border-line-strong bg-raised px-3 py-4 text-[0.8125rem] text-ink-soft
						transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-offset-2
						focus-visible:outline-focus control-hover:bg-hover control-hover:text-ink"
					onclick={openCamera}
				>
					<Camera size={18} strokeWidth={1.9} />
					Camera
				</button>

				{#if account.avatar_url}
					<button
						type="button"
						class="flex flex-1 flex-col items-center gap-2 rounded-[var(--radius-card)]
							border border-danger/40 bg-raised px-3 py-4 text-[0.8125rem] text-danger
							transition-colors duration-150 focus-visible:outline-2
							focus-visible:outline-offset-2 focus-visible:outline-focus control-hover:bg-danger-soft"
						onclick={() => (pictureStep = 'remove')}
					>
						<Trash2 size={18} strokeWidth={1.9} />
						Delete
					</button>
				{/if}
			</div>

			<p class="text-center text-[0.75rem] leading-5 text-muted">
				JPEG or PNG, up to 5 MB. You can crop it on the next step.
			</p>

			{#if cameraFailure}
				<p class="text-[0.8125rem] text-danger" role="alert">{cameraFailure}</p>
			{/if}
		</div>
	{:else if pictureStep === 'camera'}
		<div class="flex flex-col gap-4">
			<div class="overflow-hidden rounded-[var(--radius-card)] bg-ink">
				<!-- A live preview, muted so the microphone is never requested with it. -->
				<video
					bind:this={video}
					autoplay
					playsinline
					muted
					aria-label="Camera preview"
					class="mx-auto max-h-[55dvh] w-full object-contain"
				></video>
			</div>

			{#if cameraFailure}
				<p class="text-[0.8125rem] text-danger" role="alert">{cameraFailure}</p>
			{/if}
		</div>
	{:else if pictureStep === 'adjust'}
		{#if source}
			<ImageCrop
				src={source}
				ready={(confirm: (() => void) | null) => (cropConfirm = confirm)}
				on_select={(blob: Blob) => {
					oncropped(blob);
					pictureStep = null;
					// The hidden input is filled by an effect, which cannot run before
					// this tick; the form must be in the document before it submits.
					void tick().then(() => {
						const form = document.getElementById('change-avatar');
						if (form instanceof HTMLFormElement) {
							form.requestSubmit();
						}
					});
				}}
			/>
		{/if}
	{:else if pictureStep === 'remove'}
		<p class="text-[0.8125rem] text-ink-soft">
			Delete your picture? Your initials will be shown instead.
		</p>
	{/if}

	{#snippet footer()}
		{#if pictureStep === 'choose'}
			<Button variant="quiet" onclick={closePicture}>Cancel</Button>
		{:else if pictureStep === 'camera'}
			<Button
				variant="quiet"
				onclick={() => {
					stopCamera();
					pictureStep = 'choose';
				}}
			>
				Back
			</Button>
			<Button variant="primary" onclick={capture}>
				<Camera size={15} strokeWidth={2} />
				Capture
			</Button>
		{:else if pictureStep === 'adjust'}
			<Button
				variant="quiet"
				onclick={() => {
					releaseSource();
					pictureStep = 'choose';
				}}
			>
				Back
			</Button>
			<Button variant="primary" disabled={cropConfirm === null} onclick={() => cropConfirm?.()}>
				Use this picture
			</Button>
		{:else if pictureStep === 'remove'}
			<Button variant="quiet" onclick={() => (pictureStep = 'choose')}>Cancel</Button>
			<Button variant="danger" type="submit" form="remove-avatar" disabled={busy}>
				{busy ? 'Deleting…' : 'Delete picture'}
			</Button>
		{/if}
	{/snippet}
</Modal>

<form
	id="remove-avatar"
	method="POST"
	action="?/removeAvatar"
	use:enhance={() =>
		submit(() => {
			pictureStep = null;
		})}
	hidden
></form>

<!--
	The upload form. It carries the cropped blob as a File, so the action is
	unchanged: it still receives multipart `avatar` and still enforces its own size
	limit.
-->
{#if cropped}
	<form
		id="change-avatar"
		method="POST"
		action="?/avatar"
		enctype="multipart/form-data"
		use:enhance={() => submit(() => (cropped = null))}
		hidden
	>
		<!--
			The cropped blob becomes a file the form can submit. A `File` needs a name,
			and the name is used for nothing but the upload's own diagnostics.
		-->
		<input type="file" name="avatar" hidden bind:this={avatarInput} />
	</form>
{/if}

<!-- Verify email: the code arrives by mail and expires on the API's clock. -->
<Modal open={verifyingEmail} title="Verify your email" size="md" onclose={closeVerification}>
	{#if challenge}
		<form
			id="verify-email"
			method="POST"
			action="?/verifyEmail"
			use:enhance={() => submit(finishVerification)}
			class="grid gap-4"
		>
			<input type="hidden" name="session_id" value={challenge.session_id} />
			<p class="text-[0.8125rem] leading-relaxed text-ink-soft">
				Enter the 6-digit code sent to <strong class="font-medium text-ink">
					{challenge.email}
				</strong>.
			</p>
			<Field
				id="email-verification-code"
				label="Verification code"
				name="otp"
				autocomplete="one-time-code"
				required
				validate={otpRule}
				disabled={busy}
			/>
		</form>

		<div class="mt-4 text-[0.8125rem] leading-relaxed text-muted">
			{#if expiresRemaining > 0}
				Code expires in {clock(expiresRemaining)}.
			{:else}
				This code has expired.
			{/if}
			Didn't receive the email?
			<form
				method="POST"
				action="?/sendEmailVerification"
				use:enhance={() => submit(() => {})}
				class="inline"
			>
				<button
					type="submit"
					disabled={resendRemaining > 0 || busy}
					class="font-medium text-accent transition-colors duration-150 hover:text-brand
						focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus
						disabled:pointer-events-none disabled:opacity-50"
				>
					Resend the code
				</button>
			</form>
		</div>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={closeVerification}>Cancel</Button>
		{#if challenge}
			<Button
				variant="primary"
				type="submit"
				form="verify-email"
				disabled={expiresRemaining === 0 || busy}
			>
				{busy ? 'Verifying…' : 'Verify email'}
			</Button>
		{/if}
	{/snippet}
</Modal>

<style>
	/* A name is user data and can be one long unbroken word. */
	.account-name {
		min-width: 0;
		overflow-wrap: break-word;
	}

	/*
	 * The shared list gives a value a hair of top margin so a stacked pair reads
	 * as a label and its value. In the wide two-column form that margin drops the
	 * value below its term, so centre both cells in the row instead.
	 */
	@media (min-width: 40rem) {
		.account-detail {
			align-items: center;
			row-gap: 0.75rem;
		}

		.account-detail dd {
			margin-block: 0;
		}
	}
</style>
