# Changelog

Changes that affect code using the `zega` crate, newest first. File formats
(WAL, snapshot, `.graph`) have their own versions; see
[docs/graph-format.md](docs/graph-format.md).

## 0.2.6

- **Actionable ZQL diagnostics & SQLite JSON 400 hints (#220).** Adds targeted
  `help:` hints for missing target types after `->`/`<-`, misplaced `*path`/hop
  quantifiers, `@hops` in `order by`, missing fields/relationships (including
  scalar fields before `*path`), reversed arrows, `*path(...)` syntax/bounds,
  filter-walk `has`/`in` mistakes, and multi-row equality lookups, plus
  expected JSON body shapes on `POST /sql`, `/transaction`, `/deliveries`, and
  `/deliveries/batch` 400 errors.
- **Post-quantum HTTPS client TLS (#218).** Switches `rustls` crypto provider
  to `aws-lc-rs` so Zega's HTTPS clients negotiate `X25519MLKEM768`.

## 0.2.5

- **Bulk loading (#127, #128).** `zega-server import graph.jsonl --data <dir>
  --schema schema.zql --meta key=value` loads a whole graph of any size from
  JSON lines, one node or relationship per line, all or nothing, in memory
  close to the graph's resting size (the graph being built plus one line). The
  crate path is `Zega::import_json_lines(reader, &JsonLinesOptions { schema,
  meta })`, returning the same `ImportSummary` as `Zega::import`. See
  [docs/data-loading.md#bulk-loading](docs/data-loading.md#bulk-loading).

## 0.2.4

- **Batches of deliveries (APS 52).** `Zega::deliver_all` and
  `POST /deliveries/batch` apply several deliveries of one source in order, as
  one transaction with one commit; any refusal writes nothing and names the
  failed delivery (`BatchError::index`, `step` over HTTP). pg_zega's worker
  sends each round of journal rows this way.
- **Durable writes no longer wait out a timer.** File storage's group commit
  waited 5 ms before every sync unless 64 writes were pending; it now syncs as
  soon as a write waits (`wal_flush_interval` defaults to 0). pg_zega precommit
  writes went from 10.6 ms to 2.4 ms in bench-sql.

## 0.2.3

- **Delivery receipts can be pruned (APS 52).** A delivery with
  `forget_earlier` (`Payload::forget_earlier`, `"forget_earlier": true` on
  `POST /deliveries`) keeps its own receipt and drops the source's others, in
  the same WAL entry. pg_zega's delivery worker sends it on every delivery, so
  a graph keeps one receipt per database. `Payload` gains the field: build it
  with `..Payload::document(doc)` or `..Payload::default()`. A WAL holding such
  a delivery records a new operation that Zega 0.2.2 cannot read.

## 0.2.2

- **Zega + SQLite (APS 54 phases 1 and 2).** With the `sqlite` feature (on in
  the server and CLI), `--storage sqlite` keeps the log in a SQLite database
  beside the graph. `Zega::sql` and `POST /sql` run SQL against it, and
  `Zega::transaction` (`POST /transaction`) commits SQL and ZQL steps together
  or not at all.
- **Deliveries (APS 52).** `Zega::deliver` and `POST /deliveries` apply a
  payload once per `(source_id, txid)` and keep a receipt with its writes; the
  same identity with another payload is refused. A payload may carry a schema
  to store first and a `flush` (`{"all": true}`, or `labels` and
  `relationships`) to delete before that, all in one transaction. pg_zega's
  journal mode delivers through it.

## 0.2.1

- **The `addiscorp/zega` Docker image runs on Apple Silicon.** It is published
  for `linux/amd64` and `linux/arm64` (one tag, both architectures), each built
  natively; Intel Macs and most Linux pull amd64, Apple Silicon pulls arm64.
  Before, it was amd64 only, and Simien's local stack could not start on an
  Apple Silicon Mac. No change to the `zega` crate.
- **The plain server image is published from this repository** as
  `addiscorp/zega:<version>` and `:latest` when a version is promoted.
- **Updated certificate verification and trust roots** (rustls-webpki,
  webpki-roots), and the image requires Debian's patched CA package.

## Unreleased

- **`@zegadb/lib/client`: a `fetch`-only client for a running zega.** A second
  entry point of `@zegadb/lib`: `connect({ url, key?, schema? })`, then
  `query()` (sent as `QUERY /zql`, falling back to POST on a server without
  that method), `mutate()` (`POST /zql`) and `schema()` (Zega Cloud's
  `GET /schema`). Errors are `ZegaError` (the engine's own text, `help` and
  position, the server's `code`, the HTTP status) or `ZegaNetworkError` (no
  answer, aborted, timed out). A `zql` tagged template writes values into ZQL
  as escaped literals, since ZQL has no query parameters. No dependencies, no
  wasm, no Node built-ins: importing it never loads the engine. No effect on
  the `zega` crate. `npm/README.md`, "Talking to a running zega".

- **The executable is renamed `zega` -> `zega-server`, and the npm library
  `zegadb` -> `@zegadb/lib`.** The `zega` command is going to a new developer
  command line (its own repository), so two programs would otherwise share the
  name. Same flags and subcommands (`zega-server start|explorer|export|import|
  fmt|bundle|schema-diff|cloud`); release artifacts are `zega-server-<platform>`
  (was `zega-<platform>`); the Fly image runs `/usr/local/bin/zega-server`. The
  headless linked-graph host that was also called `zega-server` is now
  `zega-linked-host`. The embeddable library is `@zegadb/lib` on npm (the
  `zegadb` placeholder was never a release); the executable ships as
  `@zegadb/server-<os>-<cpu>` packages. `zega cloud` stays here for now as
  `zega-server cloud`; it moves to the new command line later. No effect on the
  `zega` crate.

- **`zega-server cloud`: a command line for Zega Cloud's public management API**
  (`https://cloud.zega.dev`). `login`, `logout` and `whoami` for an API token
  made in the dashboard; `projects`, `graphs`, `buckets`, `functions`,
  `usage`, `regions` and `function logs` to read (a table, or `--json` for the
  API's own JSON); `function deploy`, `function var set|unset` and
  `function secret set|unset` to change functions. Global flags `--api` and
  `--token-file`. No effect on the `zega` crate. README, "Manage Zega Cloud".

- **`zega-server cloud` manages: every `manage` route of the API is a command.**
  `project`, `graph`, `bucket` and `function` take `rename` and `delete`;
  `bucket create` and `function create` make one in a project; `graph key`
  and `bucket key` (`list`, `create`, `revoke`), `graph domain` (`list`, `add`,
  `remove`), `graph monitoring` (`show`, `set --keep-query-text on|off`),
  `function logging <id> on|off` and `function code <id> [--out <file>]`.
  A delete shows what it deletes and needs the id typed at a terminal, or
  `--yes`; without either it refuses before sending anything. A created key's
  secret is printed once. Money controls and tokens stay dashboard-only. No
  effect on the `zega` crate. README, "Manage Zega Cloud".

- **Read-only entry points: `Zega::run_lang_read` and `Zega::apply_zql_read`,
  and `ZegaError::NotARead`.** They run what `run_lang` and `apply_zql` run
  but refuse a `mutation` or a load (anywhere in a document) before anything
  executes: no write, no WAL entry. `zega-server` serves them as the HTTP
  `QUERY /zql` method (RFC 10008; README, "`QUERY /zql`"). `ZegaError` gained a
  variant, so an exhaustive `match` on it needs an arm for `NotARead`.

- **`zega::Value` payloads are boxed** (zegadb/zega#100). A stored property
  is 24 bytes instead of 56, so the variants that set the size moved behind
  a pointer:

  | variant | was | now |
  |---|---|---|
  | `Value::String` | `String` | `Box<str>` |
  | `Value::List` | `Vec<Value>` | `Box<[Value]>` |
  | `Value::Map` | `HashMap<String, Value>` | `Box<HashMap<String, Value>>` |
  | `Value::Vector` | `Vector` | `Box<Vector>` |

  Every variant, its discriminant and its meaning are unchanged, and
  `Box<T>` serializes exactly as `T`, so WAL, snapshot and `.graph` bytes
  are the same and files written before open as they did. Code that builds
  values should prefer `Value::from(..)` (for `&str`, `String`, `i64`,
  `bool`) or `.into()` (`Value::List(vec![..].into())`); code that matches
  on `Value::String(s)` gets a `&Box<str>`, which derefs to `&str`.
- **Only `unique` fields are indexed by value** (zegadb/zega#100). The graph
  used to index every property of every node by value; now each
  `unique { Type { field } }` of the running schema has its own index,
  built from the stored nodes when a statement first declares it and kept
  current by every write. Results are unchanged.
