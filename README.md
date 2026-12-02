# wedding-rust

Laravel Rust application with an Inertia, React, TypeScript, and Tailwind frontend.
Uses SQLite for application data, sessions, cache, and queues.

Starter: [laravel/rust](https://github.com/laravel/rust/tree/af5a71e6cc376e17101377af2498388d3012c1b6)
at revision `af5a71e6cc376e17101377af2498388d3012c1b6`.

## Local development

Copy `.env.example` to `.env`, then run:

```sh
docker compose build app
docker compose run --rm --no-deps app cargo run --locked -- key:generate
docker compose up -d --wait
docker compose logs -f app
```

Open <http://127.0.0.1:8090>. The first build takes several minutes. Rust edits
rebuild the server and queue worker; frontend edits use Vite hot reload.
Ports are configurable through `WEDDING_PORT`, `WEDDING_DB_VIEWER_PORT`, and
`WEDDING_VITE_PORT`. Start only `app` to skip the database viewer.

The read-only SQLite viewer is at <http://127.0.0.1:8092>. It is unauthenticated
and intended for local development data. All published ports bind to loopback.

Compose keeps `/data/wedding.sqlite3` and application storage in separate named
volumes. `docker compose down` preserves them; `docker compose down -v` deletes them.
Keep `.env` and its `APP_KEY` across restarts. Startup never generates a new key.
