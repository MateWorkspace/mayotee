<script lang="ts">
	import logo from '#lib/assets/mayotee-logo.png';
	let { height = 32, alt = 'Mayotee' }: { height?: number; alt?: string } = $props();
</script>

<span class="logo" style="height: {height}px">
	<img src={logo} {alt} class="logo-mark" />
</span>

<style>
	.logo {
		display: inline-flex;
		align-items: center;
	}
	.logo-mark {
		height: 100%;
		width: auto;
		object-fit: contain;
	}
	:global([data-theme='dark']) .logo-mark {
		filter: brightness(0) invert(1);
	}
</style>
