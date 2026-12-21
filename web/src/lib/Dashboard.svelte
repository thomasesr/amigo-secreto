<script lang="ts">
	import { api, ApiError, type Assignment, type Me } from '#lib/api';

	let { me, refresh }: { me: Me; refresh: () => Promise<void> } = $props();

	let wish = $state(me.wish);
	let error = $state('');
	let salvo = $state(false);
	let busy = $state(false);
	let sorteio = $state<Assignment | null>(null);

	async function run(action: () => Promise<unknown>) {
		error = '';
		busy = true;
		try {
			await action();
		} catch (e) {
			error = e instanceof ApiError ? e.message : 'algo deu errado';
		} finally {
			busy = false;
		}
	}

	const salvarDesejo = () =>
		run(async () => {
			await api.setWish(wish);
			salvo = true;
			setTimeout(() => (salvo = false), 2000);
			await refresh();
		});

	const alternarPronto = () =>
		run(async () => {
			await api.setReady(!me.ready);
			await refresh();
		});

	const revelar = () =>
		run(async () => {
			sorteio = await api.assignment();
			await refresh();
		});

	const sair = () =>
		run(async () => {
			await api.logout();
			await refresh();
		});
</script>

<header class="row">
	<h1>🎄 Olá, {me.name}</h1>
	<span class="spacer"></span>
	{#if me.is_organizer}<a class="muted" href="/admin">Painel do organizador</a>{/if}
	<button class="ghost" onclick={sair}>Sair</button>
</header>

{#if me.drawn}
	<div class="card">
		<h2>Sorteio feito 🎉</h2>
		{#if sorteio}
			<p class="muted">Você tirou</p>
			<p class="reveal">{sorteio.receiver_name}</p>
			<p class="muted">O desejo dessa pessoa</p>
			<p class="wish">{sorteio.receiver_wish || '(não escreveu nada)'}</p>
		{:else}
			<p class="muted">
				{me.viewed
					? 'Você já olhou uma vez — pode abrir de novo quando quiser lembrar.'
					: 'Ninguém mais vê isso, nem a pessoa que organiza.'}
			</p>
			<button onclick={revelar} disabled={busy}>Ver quem eu tirei</button>
		{/if}
	</div>
{:else}
	<div class="card">
		<h2>Seu desejo</h2>
		<p class="muted">Quem tirar seu nome vai ver exatamente este texto.</p>
		<textarea bind:value={wish} rows="5" placeholder="Livros, meias, um café bom..."></textarea>
		<div class="row footer">
			<button onclick={salvarDesejo} disabled={busy || me.ready}>Salvar desejo</button>
			{#if salvo}<span class="muted">salvo</span>{/if}
			{#if me.ready}<span class="muted">Desmarque "estou pronto" para editar.</span>{/if}
		</div>
	</div>

	<div class="card">
		<h2>{me.ready ? 'Você está pronto ✅' : 'Ainda não está pronto'}</h2>
		<p class="muted">{me.ready_count} de {me.participants} pessoas prontas.</p>
		<button class={me.ready ? 'ghost' : ''} onclick={alternarPronto} disabled={busy}>
			{me.ready ? 'Não estou pronto' : 'Estou pronto'}
		</button>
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

	.footer {
		margin-top: 0.75rem;
	}

	.reveal {
		font-size: 1.8rem;
		font-weight: 700;
		margin: 0.2rem 0 1rem;
	}

	.wish {
		white-space: pre-wrap;
		background: #121829;
		border-radius: 8px;
		padding: 0.75rem;
		margin: 0.2rem 0 0;
	}
</style>
