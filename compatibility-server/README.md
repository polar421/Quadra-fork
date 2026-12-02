# Quadra compatibility collector

A small Cloudflare Worker with a D1 database that implements the collector
contract in [`../COMPATIBILITY_REPORTS.md`](../COMPATIBILITY_REPORTS.md). The
desktop client is configured with the deployed origin through
`QUADRA_COMPATIBILITY_ENDPOINT`.

## Deploy

These commands need a Cloudflare account and the Wrangler CLI. They are not run
by the desktop app.

```sh
cd compatibility-server
npx wrangler d1 create quadra-compatibility
```

Copy the returned database ID into `wrangler.toml`, then create the table:

```sh
npx wrangler d1 execute quadra-compatibility --remote --file=schema.sql
npx wrangler deploy
```

The Worker name in `wrangler.toml` is only a default; rename it if you already
have a project with that name. Use the deployed origin as the endpoint:

```sh
QUADRA_COMPATIBILITY_ENDPOINT=https://quadra-compatibility.<account>.workers.dev ./quadra
```

For local development, run Wrangler on loopback and point Quadra at it:

```sh
npx wrangler d1 execute quadra-compatibility --local --file=schema.sql
npx wrangler dev --local --port 8787
QUADRA_COMPATIBILITY_ENDPOINT=http://127.0.0.1:8787 cargo run
```

## Endpoints

`POST /v1/reports` accepts one schema-1 report as JSON. It validates and
sanitises every field, ignores unknown fields, caps the body at 16 KiB and
stores only the expected columns. It returns `204` on success and `400` for an
invalid report. No IP address, account, cookie or client identifier is stored.

`GET /v1/overview` returns the aggregate JSON described in the contract. It
reads only the grouping columns, never the raw request body, caps each group
list at 50 entries and hides groups smaller than three reports so a single
machine is not identifiable. Responses are JSON with a five-minute cache hint.

`GET /` is a health check returning `{ "ok": true }`.

## Privacy and retention

The collector does not store request bodies, headers, IP addresses or user
agents. A report has no installation ID, so it cannot be joined to a person's
history. The client sends a date, not a timestamp.

D1 keeps reports until the operator deletes them. Choose and document a
retention window, and avoid publishing groups smaller than the anonymity
threshold your deployment uses. The reference overview returns all groups up
to 50; a public deployment that needs stronger anonymity should filter small
groups before serving the overview.

Abuse protection is intentionally left to Cloudflare and the operator. If you
add rate limiting that needs client IPs, keep those addresses out of the report
table and out of any exported overview.

## Tests

The pure validation and aggregation code has no runtime dependencies:

```sh
cd compatibility-server
npm test
npm run check
```
