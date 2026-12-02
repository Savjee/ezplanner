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
| `DATABASE_URL` | The SQLite database, such as `sqlite://database/sqlite/database.sqlite?mode=rwc` |

## API

- `GET /api/today`: today's filled-in entries
- `GET /api/overview`: upcoming filled-in entries, grouped by day

## Database

The schema and the `migrations` table are compatible with the earlier Laravel PHP version,
so an existing `database.sqlite` works as is: `migrate` sees the `planning_items` migration as already run.

## License
[MIT license](https://opensource.org/licenses/MIT).
