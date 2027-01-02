<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { RefreshCw } from 'lucide-svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import CenteredPage from '#lib/components/shell/CenteredPage.svelte';
	import Logo from '#lib/components/ui/Logo.svelte';

	const notFound = $derived(page.status === 404);
	const serverError = $derived(page.status >= 500);
	const retryHref = $derived(page.url.href);
	const title = $derived(
		notFound ? 'Page not found' : serverError ? 'Something went wrong' : 'Request unavailable'
	);
	const message = $derived(
		notFound
			? 'The page may have moved, or the address may be incorrect.'
			: serverError
				? 'Mayotee could not load this page. Try again in a moment.'
				: (page.error?.message ?? 'Mayotee could not complete this request.')
	);
</script>

<svelte:head>
	<title>{page.status} {title} | Mayotee</title>
</svelte:head>

<CenteredPage class="px-5 py-10">
	<section
		class="w-full max-w-2xl overflow-hidden rounded-[var(--radius-card)] border border-line bg-raised shadow-card"
	>
		<div class="flex items-center gap-2.5 border-b border-line bg-sunken px-6 py-4 sm:px-9">
			<Logo height={27} />
			<span class="text-sm font-semibold text-ink">Mayotee</span>
		</div>
		<div class="grid gap-5 px-6 py-8 sm:grid-cols-[auto_minmax(0,1fr)] sm:gap-7 sm:p-9">
			<p class="text-5xl leading-none font-semibold tracking-tight text-brand tabular">
				{page.status}
			</p>
			<div class="min-w-0">
				<h1 class="text-2xl font-semibold text-balance wrap-break-word text-ink">{title}</h1>
				<p class="mt-2 text-sm text-ink-soft">{message}</p>
				<div class="mt-5 flex flex-wrap items-center gap-2.5">
					{#if serverError}
						<span data-sveltekit-reload>
							<Button variant="primary" href={retryHref}>
								<RefreshCw size={15} aria-hidden="true" />
								Try again
							</Button>
						</span>
					{/if}
					<Button variant={serverError ? 'secondary' : 'primary'} href={resolve('/')}>
						Back to Mayotee
					</Button>
				</div>
			</div>
		</div>
	</section>
</CenteredPage>
