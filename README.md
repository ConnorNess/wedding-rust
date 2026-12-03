# wedding-rust

Laravel Rust application with an Inertia, React, TypeScript, and Tailwind frontend.
Uses SQLite for application data, sessions, cache, and queues.
Requires Docker and a current Docker Compose plugin. The deploy override uses
Docker Compose's [`!override` merge tag](https://docs.docker.com/reference/compose-file/merge/#replace-value).
Rust and Node run inside Docker; host installations are optional.

Starter: [laravel/rust](https://github.com/laravel/rust/tree/af5a71e6cc376e17101377af2498388d3012c1b6)
at revision `af5a71e6cc376e17101377af2498388d3012c1b6`.

## Local development

For a fresh checkout, copy `.env.example` to `.env` (`Copy-Item .env.example .env`
in PowerShell, or `cp .env.example .env` on Linux), then run:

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
Keep an existing `.env` when updating or restoring a checkout. Generate a separate
key once for each new environment.

## Administrator provisioning

Create an administrator interactively with a hidden password prompt (6 characters
minimum, 72 bytes maximum):

```sh
docker compose exec app target/debug/wedding-rust admin:create "Site owner" admin
```

On a deployment, use `target/release/wedding-rust` and both Compose files.
The command refuses to overwrite or promote any existing account.
The second argument is the sign-in username. Add `--email owner@example.com`
to set an optional contact address. Usernames are case-insensitive and use
3–40 letters, digits, dots, underscores or hyphens.

Recover an Admin account through a new hidden password prompt:

```sh
docker compose exec app target/debug/wedding-rust admin:reset-password admin
```

This invalidates the Admin's existing sessions. Admin accounts cannot be changed
or recovered through the web interface.

For unattended startup, set `WEDDING_ADMIN_NAME`, `WEDDING_ADMIN_USERNAME`, and
`WEDDING_ADMIN_PASSWORD_FILE` in the container environment. Mount a UTF-8 password
file at that container path with a read-only volume or Docker secret; the file
may end with a newline. For example, add this to a private Compose override:

```yaml
services:
    app:
        environment:
            WEDDING_ADMIN_NAME: 'Site owner'
            WEDDING_ADMIN_USERNAME: admin
            WEDDING_ADMIN_EMAIL: owner@example.com
            WEDDING_ADMIN_PASSWORD_FILE: /run/secrets/wedding_admin_password
        volumes:
            - ./storage/app/admin-password:/run/secrets/wedding_admin_password:ro
```

Keep the password file outside version control. Startup provisions the Admin after
migrations, before serving requests. Repeated startup leaves an existing Admin's
name and credentials unchanged; an existing non-admin username or duplicate email
causes an error. `WEDDING_ADMIN_EMAIL` is optional and must be unique if set.
Incomplete configuration or an unreadable password file for a new Admin stops startup.
Remove the provisioning settings and mount after setup if preferred.

Admin accounts are provisioned only through commands or startup. Other users are
created by an Admin or Betrothed in the Users section; public registration is unavailable.
The website requires login: visitors land on the sign-in page, and signing out
returns them there. Signed-in users can access the home page.
The roles are Admin, Betrothed, Chief attendant, Wedding party and Guest. Any
number of people can be Betrothed; roles make no assumptions about relationships.

## Guest access and account setup

Local development includes 12 sample users, created once by the
`2026_12_03_000002_add_local_test_users` migration. It skips every environment
except `APP_ENV=local` and never creates Admin accounts. Known sample credentials
are for local testing only.

| Username | Role | Password |
| --- | --- | --- |
| `test.alex`, `test.jordan`, `test.taylor` | Betrothed | `testing` |
| `test.morgan`, `test.robin` | Chief attendant | `testing` |
| `test.riley`, `test.casey`, `test.avery` | Wedding party | `testing` |

Guest codes: Sam uses `TESTGUEST00000000001`, Charlie uses
`TESTGUEST00000000002`, Jamie uses `TESTGUEST00000000003`, and Drew uses
`TESTGUEST00000000004`. All 12 sample accounts are active.

Create each person with their name, role and optional unique email. Guests receive
a personal reusable link and a code; other non-admins receive a seven-day setup
link to choose their own username and password. No email delivery is required.
Password sign-in is for non-Guest accounts; Guests use their code or access link.

New links are displayed only once. Copy and share them privately before leaving
the page. Existing links cannot be retrieved. Admin and Betrothed users can edit
all non-admins, including other Betrothed users, and generate replacement links
or revoke access. Replacements invalidate older links and existing sessions;
reissuing setup for an active account also disables its password until setup is
completed again. The existing username stays reserved during recovery.

Role changes require confirmation and end existing sessions. Moving between Guest
and another role clears old credentials and produces a new link for the new role.
Changes between other non-admin roles retain completed credentials. Actions on
your own account sign you out immediately; save any replacement link displayed.

Link secrets use URL fragments, which are removed by the page before submission.
The database stores only their SHA-256 hashes. Setup tokens are single-use; Guest
codes remain valid until replaced or revoked. Account access is tied to a session
version so revocation works even when the user has no password.

## Homelab deployment

Use a dedicated checkout on the homelab host, for example `~/docker/wedding-rust`.
Run commands from that directory. Confirm the intended host and Docker context,
available ports, and the existing Cloudflared network before starting services:

```sh
docker context show
docker info --format '{{.Name}}'
docker compose version
docker network inspect cloudflared_default --format '{{range .IPAM.Config}}{{.Subnet}}{{println}}{{end}}'
ss -ltn
```

The project is named `wedding-rust`; its volumes are separate from Lavemill and
the other homelab projects. Default host ports are 8090 (app), 8092 (viewer), and
5174 (Vite). Verify availability against the current host, then change the
`WEDDING_*_PORT` values as needed.

Complete initial key generation as above, then add these settings to the host's
existing `.env`. Replace the example origin and CIDR placeholder with the actual
public hostname and network inspection result:

```dotenv
WEDDING_ORIGIN=https://wedding.example.com
WEDDING_TRUSTED_PROXIES=REPLACE_WITH_INSPECTED_CIDR
WEDDING_TUNNEL_NETWORK=cloudflared_default
```

`WEDDING_TRUSTED_PROXIES` accepts comma-separated IP addresses or CIDRs. Use the
inspected tunnel network CIDR, or the Cloudflared container's stable IP. The
external network must exist and contain Cloudflared. Set `WEDDING_TUNNEL_NETWORK`
to its actual name if the host differs from the homelab map.

```sh
docker compose stop sqlite-web
docker compose -f compose.yaml -f compose.deploy.yaml config --quiet
docker compose -f compose.yaml -f compose.deploy.yaml up -d --build --force-recreate --wait app
```

Use both Compose files whenever starting or recreating deployment services,
including after source or `.env` changes. The first release compile can take
more than ten minutes. View progress with `docker compose logs -f app`.

Deployment retains the checkout and build-cache mounts, builds the locked Rust
release binary and frontend assets, removes the Vite hot marker, and applies
pending migrations before starting the server and queue worker. It disables
debug output and file watching. Failed initialization exits before serving; the
restart policy retries, and the logs show the failure. Health checks allow up to
30 minutes for cold builds.

Only the app joins the tunnel network. Set the chosen public hostname's
Cloudflared service URL to `http://wedding-rust:8000`. That alias is reachable
from the containerized tunnel. Deployment publishes only the app's loopback HTTP
port; the viewer requires the `tools` profile and Vite does not run. Stop any
existing development viewer before switching modes, as shown above.

Check the actual tunnel route on the host, then verify the public `/up` returns
HTTP 200 and the welcome page loads its compiled assets. The container health
check supplies the configured hostname for production host validation. To check
the deployment port directly, send the same public `Host` header.

To return this checkout to development:

```sh
docker compose up -d --build --force-recreate --wait
```

## Checks and migrations

These maintenance commands use the base Compose project and its existing volumes.
They bypass the normal server startup command:

```sh
docker compose run --rm --no-deps app cargo fmt --check
docker compose run --rm --no-deps app cargo clippy --locked --all-targets -- -D warnings
docker compose run --rm --no-deps app cargo test --locked
docker compose run --rm --no-deps app npm run types:check
docker compose run --rm --no-deps app npm run check
docker compose run --rm --no-deps app npm run build
docker compose run --rm --no-deps app cargo run --locked -- migrate
docker compose exec app sqlite3 /data/wedding.sqlite3 .schema
```

Add forward migrations under `database/migrations/` and apply them locally with
the migration command above. Leave migrations already applied on shared databases
unchanged. Deployment runs migrations automatically with `--force`.

The starter's pinned npm dependencies currently report two high advisories through
`vgpu`'s MCP SDK dependency. Review `npm audit` when updating dependencies; the
starter lockfile is retained without npm's suggested breaking downgrade.

## Backup and restore

Create a local `backups` directory once with `mkdir backups`. For a consistent
SQLite snapshot, use SQLite's backup command, then copy the result to the host:

```sh
docker compose exec app mkdir -p /data/backups
docker compose exec app sqlite3 /data/wedding.sqlite3 ".backup /data/backups/wedding.sqlite3"
docker compose cp app:/data/backups/wedding.sqlite3 ./backups/wedding.sqlite3
docker compose exec app tar -czf /data/backups/storage.tar.gz -C /app storage
docker compose cp app:/data/backups/storage.tar.gz ./backups/storage.tar.gz
```

The SQLite command works while the app is running and includes committed WAL
contents. For a backup coordinated with uploaded files, stop the app and viewer
and use a maintenance container to capture both volumes while writes are stopped.
Keep the host's `.env`, especially its `APP_KEY`, with the backup in private
storage. The database, backups directory, and environment files are ignored by Git.

Restore with all database readers and writers stopped. The commands below replace
the database and restore application storage from the selected backup:

```sh
docker compose stop app sqlite-web
docker compose run --rm --no-deps --volume ./backups:/restore:ro app sqlite3 /data/wedding.sqlite3 ".restore /restore/wedding.sqlite3"
docker compose run --rm --no-deps --volume ./backups:/restore:ro app tar -xzf /restore/storage.tar.gz -C /app
docker compose run --rm --no-deps app sqlite3 /data/wedding.sqlite3 "PRAGMA integrity_check;"
```

Restore the matching `.env`, then start development or deployment using the
appropriate startup command above. Pending forward migrations run at startup.
For an exact replacement of uploads, restore into an empty application-storage
volume; tar extraction otherwise preserves files absent from the archive.
