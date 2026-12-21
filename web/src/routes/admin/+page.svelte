<script lang="ts">
	import { api, ApiError, type Status } from '#lib/api';

	let status = $state<Status | null>(null);
	let error = $state('');
	let busy = $state(false);
	let loading = $state(true);

	async function refresh() {
		try {
			status = await api.status();
			error = '';
		} catch (e) {
			error = e instanceof ApiError ? e.message : 'algo deu errado';
		} finally {
			loading = false;
		}
	}

	async function run(action: () => Promise<unknown>) {
		error = '';
		busy = true;
		try {
			await action();
			await refresh();
		} catch (e) {
			error = e instanceof ApiError ? e.message : 'algo deu errado';
		} finally {
			busy = false;
		}
	}

	function sortear() {
		if (!confirm('Sortear agora? Depois disso ninguém mais entra nem edita o desejo.')) return;
		run(() => api.draw());
	}

	function resetar() {
		if (!confirm('Apagar o sorteio e recomeçar? Todos os pares atuais serão perdidos.')) return;
		run(() => api.reset());
	}

	function remover(id: number, nome: string) {
		if (!confirm(`Remover ${nome} do amigo secreto?`)) return;
		run(() => api.removeParticipant(id));
	}

	refresh();
	const timer = setInterval(refresh, 5000);
	$effect(() => () => clearInterval(timer));
</script>

<header class="row">
	<h1>🎅 Painel do organizador</h1>
	<span class="spacer"></span>
	<a class="muted" href="/">Voltar</a>
</header>

{#if loading}
	<p class="muted">Carregando…</p>
{:else if status}
	<div class="card">
		<h2>
			{status.drawn_at ? 'Sorteio feito 🎉' : 'Aguardando todo mundo ficar pronto'}
		</h2>
		<p class="muted">
			{status.ready_count} de {status.participants.length} prontos ·
			{status.viewed_count} já viram o resultado
		</p>
		<div class="row">
			{#if status.drawn_at}
				<button class="ghost" onclick={resetar} disabled={busy}>Refazer sorteio</button>
			{:else}
				<button onclick={sortear} disabled={busy}>Sortear</button>
				<button
					class="ghost"
					onclick={() => run(() => api.setRegistration(!status!.registration_open))}
					disabled={busy}
				>
					{status.registration_open ? 'Fechar inscrições' : 'Abrir inscrições'}
				</button>
			{/if}
		</div>
		<p class="muted note">Os pares ficam escondidos até de você — você também participa.</p>
	</div>

	<div class="card">
		<h2>Participantes</h2>
		<ul>
			{#each status.participants as p (p.id)}
				<li class="row">
					<span class="name">{p.name}{p.is_organizer ? ' 👑' : ''}</span>
					<span class={p.ready ? 'ok' : 'muted'}>{p.ready ? 'pronto' : 'não pronto'}</span>
					{#if !p.has_wish}<span class="muted">sem desejo</span>{/if}
					{#if status.drawn_at}
						<span class={p.viewed_at ? 'ok' : 'muted'}>
							{p.viewed_at ? 'viu o sorteio' : 'ainda não viu'}
						</span>
					{/if}
					<span class="spacer"></span>
					{#if !status.drawn_at && !p.is_organizer}
						<button class="ghost small" onclick={() => remover(p.id, p.name)} disabled={busy}>
							remover
						</button>
					{/if}
				</li>
			{/each}
		</ul>
	</div>
{/if}

{#if error}<p class="error">{error}</p>{/if}

<style>
	.spacer {
		flex: 1;
	}

	header {
		margin-bottom: 1.5rem;
	}

	ul {
		list-style: none;
		margin: 0;
		padding: 0;
	}

	li {
		padding: 0.6rem 0;
		border-top: 1px solid var(--line);
		font-size: 0.95rem;
	}

	li:first-child {
		border-top: 0;
	}

	.name {
		font-weight: 600;
	}

	.ok {
		color: var(--ok);
	}

	.note {
		margin-bottom: 0;
	}

	.small {
		padding: 0.3rem 0.6rem;
		font-size: 0.85rem;
	}
</style>
