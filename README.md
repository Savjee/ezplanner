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
| `MCP_TOKEN` | The token agents use for the MCP server, which is off without it |
| `DATABASE_URL` | The SQLite database, such as `sqlite://database/sqlite/database.sqlite?mode=rwc` |

## API

- `GET /api/today`: today's filled-in entries
- `GET /api/overview`: upcoming filled-in entries, grouped by day

## MCP server

Agents can read and fill in the planner over the [Model Context Protocol](https://modelcontextprotocol.io),
at `/mcp` (Streamable HTTP). Set `MCP_TOKEN` to a long random value, such as from `openssl rand -hex 32`,
and give the agent that token as a bearer token. In Claude Code, for example:

```shell
claude mcp add --transport http ezplanner https://planner.example.com/mcp --header "Authorization: Bearer <token>"
```

| Tool | What it does |
| --- | --- |
| `get_planning` | Read every day of a period, including the empty ones |
| `set_planning_entry` | Fill in, replace, or clear one section of one day |
| `popular_dishes` | The most eaten dishes in `MEALS_SECTION` |
| `search_planning` | Find entries by text, such as when a dish was last eaten |

## Database

The schema and the `migrations` table are compatible with the earlier Laravel PHP version,
so an existing `database.sqlite` works as is: `migrate` sees the `planning_items` migration as already run.

## License
[MIT license](https://opensource.org/licenses/MIT).
