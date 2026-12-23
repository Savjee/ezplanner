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
| `DATABASE_URL` | The SQLite database, such as `sqlite://database/sqlite/database.sqlite?mode=rwc` |

## API

- `GET /api/today`: today's filled-in entries
- `GET /api/overview`: upcoming filled-in entries, grouped by day

## Home Assistant

The planner works in a plain iframe, such as a [webpage dashboard](https://www.home-assistant.io/dashboards/dashboards/#webpage-dashboard)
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
