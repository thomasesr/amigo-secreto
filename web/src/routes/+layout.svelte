<script lang="ts">
	import favicon from '#lib/assets/favicon.svg';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<title>Amigo Secreto Natal</title>
</svelte:head>

<main>
	{@render children()}
</main>

<style>
	:global(:root) {
		--bg: #0f1420;
		--card: #1a2133;
		--line: #2c3550;
		--text: #e8ecf5;
		--muted: #93a0bd;
		--accent: #e5484d;
		--ok: #46a758;
		color-scheme: dark;
	}

	:global(body) {
		margin: 0;
		background: var(--bg);
		color: var(--text);
		font: 16px/1.5 system-ui, -apple-system, 'Segoe UI', sans-serif;
	}

	:global(h1, h2) {
		margin: 0 0 0.5rem;
		line-height: 1.2;
	}

	:global(button) {
		background: var(--accent);
		color: #fff;
		border: 0;
		border-radius: 8px;
		padding: 0.6rem 1rem;
		font: inherit;
		font-weight: 600;
		cursor: pointer;
	}

	:global(button:disabled) {
		opacity: 0.45;
		cursor: not-allowed;
	}

	:global(button.ghost) {
		background: transparent;
		border: 1px solid var(--line);
		color: var(--muted);
		font-weight: 500;
	}

	:global(input, textarea) {
		width: 100%;
		box-sizing: border-box;
		background: #121829;
		border: 1px solid var(--line);
		border-radius: 8px;
		color: var(--text);
		font: inherit;
		padding: 0.6rem 0.75rem;
	}

	:global(.card) {
		background: var(--card);
		border: 1px solid var(--line);
		border-radius: 14px;
		padding: 1.25rem;
		margin-bottom: 1rem;
	}

	:global(.muted) {
		color: var(--muted);
	}

	:global(.error) {
		color: var(--accent);
		margin: 0.5rem 0 0;
	}

	:global(.row) {
		display: flex;
		gap: 0.75rem;
		align-items: center;
		flex-wrap: wrap;
	}

	main {
		max-width: 680px;
		margin: 0 auto;
		padding: 2rem 1rem 4rem;
	}
</style>
