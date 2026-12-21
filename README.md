# 🎄 Amigo Secreto Natal

App web de amigo secreto: cada pessoa entra com nome e senha, escreve o desejo
de presente e marca "estou pronto". Quando todo mundo está pronto, quem organiza
dispara o sorteio. O painel do organizador mostra quem está pronto e quem já
abriu o resultado — mas **nunca** mostra os pares.

## Stack

- **Backend:** Rust + axum + SQLite (sqlx), senhas com Argon2
- **Frontend:** SvelteKit (SPA, adapter-static) + TypeScript, build com bun
- **Deploy:** uma imagem Docker que serve a API e os arquivos estáticos

## Como funciona

1. A **primeira conta criada vira a organizadora** do evento.
2. Cada pessoa escreve seu desejo e marca que está pronta.
3. Com todo mundo pronto, quem organiza clica em **Sortear**. As inscrições
   fecham e os desejos congelam.
4. Cada pessoa abre "Ver quem eu tirei". A primeira abertura marca o horário
   que aparece no painel como *viu o sorteio*.

O sorteio embaralha os participantes e os liga em um único ciclo
(`a → b → c → a`): ninguém tira a si mesmo e não existem pares mútuos. O
sorteio exige **no mínimo 3 participantes** — com duas pessoas o par mútuo é o
único arranjo possível.

## Rodando em desenvolvimento

Dois processos: a API na porta 8080 e o Vite na 5173 (com proxy de `/api`).

```bash
cargo run                      # API em http://127.0.0.1:8080
cd web && bun install && bun run dev   # UI em http://localhost:5173
```

## Rodando o build completo local

```bash
cd web && bun run build && cd ..
cargo run --release            # serve a UI e a API em http://127.0.0.1:8080
```

## Docker

```bash
docker compose up --build -d
```

Ou pelo script de build, que marca a imagem com o commit exato que a gerou:

```bash
scripts/build.sh                      # tags :<sha-curto> e :latest
scripts/build.sh --run 8080           # builda e sobe o container
scripts/build.sh -r ghcr.io/seu-user --push   # publica num registry
scripts/build.sh --help               # todas as opções
```

Builds com a árvore suja ganham o sufixo `-dirty` e o script se recusa a
publicá-las — uma imagem assim não corresponde a nenhum commit.

A aplicação sobe em `http://localhost:8080` e o banco fica no volume
`amigo-data` (`/data/amigo.db` dentro do container).

## Variáveis de ambiente

| Variável        | Padrão          | Descrição                                        |
| --------------- | --------------- | ------------------------------------------------ |
| `PORT`          | `8080`          | Porta HTTP                                       |
| `DATABASE_PATH` | `data/amigo.db` | Arquivo SQLite (criado automaticamente)          |
| `STATIC_DIR`    | `web/build`     | Pasta com o build do SvelteKit                   |
| `SECURE_COOKIES`| `false`         | `true` quando estiver atrás de HTTPS             |
| `RUST_LOG`      | `info`          | Filtro de log do `tracing`                       |

## API

| Método | Rota                           | Quem pode    |
| ------ | ------------------------------ | ------------ |
| POST   | `/api/register`                | todos        |
| POST   | `/api/login`                   | todos        |
| POST   | `/api/logout`                  | logado       |
| GET    | `/api/me`                      | logado       |
| PUT    | `/api/me/wish`                 | logado       |
| POST   | `/api/me/ready`                | logado       |
| GET    | `/api/me/assignment`           | logado       |
| GET    | `/api/admin/status`            | organizador  |
| POST   | `/api/admin/draw`              | organizador  |
| POST   | `/api/admin/reset`             | organizador  |
| POST   | `/api/admin/registration`      | organizador  |
| DELETE | `/api/admin/participants/{id}` | organizador  |

Sessão é um cookie `amigo_session` HttpOnly + SameSite=Lax, válido por 30 dias.

## Testes

```bash
cargo test        # inclui as propriedades do sorteio (sem auto-sorteio, ciclo único)
```
