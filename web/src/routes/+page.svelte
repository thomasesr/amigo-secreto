<script lang="ts">
	import { api, type Me } from '#lib/api';
	import Dashboard from '#lib/Dashboard.svelte';
	import Login from '#lib/Login.svelte';

	let me = $state<Me | null>(null);
	let loading = $state(true);

	async function refresh() {
		try {
			me = await api.me();
		} catch {
			me = null;
		} finally {
			loading = false;
		}
	}

	refresh();
</script>

{#if loading}
	<p class="muted">Carregando…</p>
{:else if me}
	<Dashboard {me} {refresh} />
{:else}
	<Login onauth={refresh} />
{/if}
