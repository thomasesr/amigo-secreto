<script lang="ts">
	import { api, ApiError } from '#lib/api';

	let { onauth }: { onauth: () => void } = $props();

	let modo = $state<'entrar' | 'criar'>('entrar');
	let name = $state('');
	let password = $state('');
	let error = $state('');
	let busy = $state(false);

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		error = '';
		busy = true;
		try {
			if (modo === 'entrar') {
				await api.login(name, password);
			} else {
				await api.register(name, password);
			}
			onauth();
		} catch (e) {
			error = e instanceof ApiError ? e.message : 'algo deu errado';
		} finally {
			busy = false;
		}
	}
</script>

<h1>🎄 Amigo Secreto Natal</h1>
<p class="muted">
	Entre para escrever seu desejo. A primeira conta criada vira a organizadora do sorteio.
</p>

<form class="card" onsubmit={submit}>
	<div class="row">
		<button type="button" class={modo === 'entrar' ? '' : 'ghost'} onclick={() => (modo = 'entrar')}>
			Entrar
		</button>
		<button type="button" class={modo === 'criar' ? '' : 'ghost'} onclick={() => (modo = 'criar')}>
			Criar conta
		</button>
	</div>

	<label>
		<span class="muted">Nome</span>
		<input bind:value={name} autocomplete="username" required />
	</label>

	<label>
		<span class="muted">Senha</span>
		<input
			type="password"
			bind:value={password}
			autocomplete={modo === 'entrar' ? 'current-password' : 'new-password'}
			required
		/>
	</label>

	<button type="submit" disabled={busy}>
		{modo === 'entrar' ? 'Entrar' : 'Criar conta'}
	</button>

	{#if error}<p class="error">{error}</p>{/if}
</form>

<style>
	label {
		display: block;
		margin: 1rem 0;
	}

	label span {
		display: block;
		font-size: 0.85rem;
		margin-bottom: 0.3rem;
	}
</style>
