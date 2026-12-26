# EZPlanner

A small family planner: one row per day for the coming weeks, with a text field per person.
Built with [Laravel for Rust](https://laravel.com/rust/docs) and Inertia + React.

## Development

```shell
cp .env.example .env
cargo run -- key:generate --show   # paste into APP_KEY
cargo run -- migrate
npm install
npm run dev                         # app on http://127.0.0.1:8000
```

Run the tests with `cargo test`, and check the frontend with `npm run types:check` and `npm run check`.

## Configuration

| Variable | Meaning |
| --- | --- |
| `SECTIONS` | The columns per day, such as `Wij,Lewis,Vince` |
| `PLANNER_DAYS` | How many days after today to show (default `20`) |
| `APP_URL` | The app's address. In production, requests for any other host get a `400` |
| `FRAME_ANCESTORS` | The sites that may show the planner in an iframe, separated by commas (default: none) |
| `SESSION_SECURE_COOKIE` | Whether cookies are HTTPS-only (default: when `APP_URL` starts with `https://`) |
| `DATABASE_URL` | The SQLite database, such as `sqlite://database/sqlite/database.sqlite?mode=rwc` |

## Hosting

Every push to `master` publishes `ghcr.io/savjee/ezplanner:master`, which `docker-compose.yml` runs with the
database in the `ezplanner-database` volume. In [Dokploy](https://docs.dokploy.com/docs/core/docker-compose):

1. Create a Compose service from this repository, with `docker-compose.yml` as its path.
2. Set the environment variables. `APP_KEY`, `APP_URL`, and `SECTIONS` are required:

   ```ini
   # From: docker run --rm ghcr.io/savjee/ezplanner:master ./ezplanner key:generate --show
   APP_KEY=
   APP_URL=https://planner.example.com
   SECTIONS=Wij,Lewis,Vince
   ```

3. Add a domain for the `app` service on port `8080`. Its host must be the one in `APP_URL`.

To bring an existing database along, stop the old container and the new one, and copy the file into the volume:

```shell
docker run --rm -v ezplanner-database:/data -v "$PWD":/from debian:trixie-slim cp /from/database.sqlite /data/
```

Without Dokploy, put the variables in `.env`, publish the port by adding `ports: ['8080:8080']` to the service,
and run `docker compose up -d`.

## API

- `GET /api/today`: today's filled-in entries
- `GET /api/overview`: upcoming filled-in entries, grouped by day

## MCP server

Agents can read and fill in the planner over the [Model Context Protocol](https://modelcontextprotocol.io),
at `/mcp` (Streamable HTTP). Create a token for each agent under Settings → MCP-tokens and give it to the agent as
a bearer token. The planner stores only a hash, so it shows the token once; revoke it there to lock that agent out.
In Claude Code, for example:

```shell
claude mcp add --transport http ezplanner https://planner.example.com/mcp --header "Authorization: Bearer <token>"
```

Anyone who can open the planner can create a token, which gives no more access than the planner itself.

| Tool | What it does |
| --- | --- |
| `get_planning` | Read every day of a period, including the empty ones |
| `set_planning_entry` | Fill in, replace, or clear one section of one day |
| `popular_dishes` | The most eaten dishes in `MEALS_SECTION` |
| `search_planning` | Find entries by text, such as when a dish was last eaten |

## Home Assistant

Behind an ingress proxy, such as the [Ingress integration](https://github.com/lovelylain/hass_ingress), the planner
uses the path from the `X-Ingress-Path` header for its links, requests and assets. It then works wherever Home Assistant
does, also away from home, and needs no `FRAME_ANCESTORS`. If you open Home Assistant over plain HTTP while `APP_URL`
uses HTTPS, set `SESSION_SECURE_COOKIE=false`: browsers drop HTTPS-only cookies on HTTP pages, and every change then
fails with a `419`.

The planner also works in a plain iframe, such as a [webpage dashboard](https://www.home-assistant.io/dashboards/dashboards/#webpage-dashboard)
or webpage card, without a custom integration:

1. List every address you open Home Assistant on, including the port:
   `FRAME_ANCESTORS=https://ha.example.com,http://192.168.1.10:8123`
2. Set `APP_URL` to the planner's own address, and use that same address in Home Assistant.

If you open Home Assistant over HTTPS, the planner needs HTTPS too, because browsers block HTTP pages inside HTTPS ones.
The device showing the dashboard must be able to reach the planner itself: unlike an ingress proxy, an iframe doesn't go
through Home Assistant. The planner has no login, so don't put it on the public internet without one in front of it.

## Database

The schema and the `migrations` table are compatible with the earlier Laravel PHP version,
so an existing `database.sqlite` works as is: `migrate` sees the `planning_items` migration as already run.

## License
[MIT license](https://opensource.org/licenses/MIT).
