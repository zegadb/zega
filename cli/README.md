# zega

The [Zega](https://zega.dev) local developer CLI: run a local `zega-server` database, open the local graph explorer, and serve Zega tools to agents over MCP.

**zega prints JSON; add `--human` for people.** Every command prints JSON on stdout (one value per result, one line per event for the ones that keep running), asks nothing, and prints no colour, logo or table, on a terminal too. `--human` gives the readable form: tables, the logo and banners, colour, readable errors and questions. The help is JSON as well.

The npm package is `zegadb`; the command is `zega`. (The Rust database binary is `zega-server`; the embeddable library is `@zegadb/lib`.)

## install

Build from source:

```
bun install
bun run build        # dist/zega-darwin-arm64, -darwin-x64, -linux-x64, -windows-x64.exe
```

or run it from source: `bun run start -- <command>`.

## commands

```
zega start [args]                    run the zega-server that ships with this CLI (zega-server start)
zega explorer [--port 9343]          run the explorer against a local database
zega mcp                             serve Zega tools to an MCP client over stdio
zega mcp config --client <client>    print the client's connection command or config
```

Global options: `--human`, `--nopretty`.

### start

`zega start [args]` runs `zega-server start [args]`, the database server that ships with this CLI: the arguments are passed through untouched (`zega start --data ./data --port 9342`, `--host 0.0.0.0 --token-file ./token`; `--help` is the server's own), stderr is the server's, and the exit code is the server's (128 plus the signal if it was killed by one). SIGTERM and SIGHUP sent to `zega` reach the server; so does SIGINT unless a terminal is attached, where Ctrl-C already reaches both. What is `zega`'s own, taken out of the arguments: `--explorer`, `--explorer-port <n>`, `--human` and `--server <path>`.

It says what is running as one JSON line, an event; whatever else the server prints on stdout is passed on one `{"event":"output","line":...}` per line, so that stdout is all JSON:

```
{"event":"ready","server":{"url":"http://127.0.0.1:9342","status":"running"},"explorer":{"url":null,"status":"stopped"}}
```

With `--human` it says it in a banner (a tagline, a rule, a line each, and on a terminal the mark above), and the server's own lines are passed on as they are:

```
  ➜  Local:     http://127.0.0.1:9342
  ➜  Explorer:  (stopped)
       zega start --explorer
```

`zega start --explorer` starts the server and serves the explorer (below) on the same database, on 9343 (`--explorer-port <n>`; 0 chooses a free one); both lines then have their addresses. If the server needs a token (`--token-file`), the explorer adds it to the requests it passes on: the page never has it.

Which server: the binary of the npm package `@zegadb/server-<os>-<cpu>` (`darwin-arm64`, `darwin-x64`, `linux-x64`, `win32-x64`; one file, `bin/zega-server`), which `zegadb` lists as optionalDependencies at the exact version of the zega release this CLI is tested against. It is looked for from where the CLI's code is, then from where the running executable is, in each one's `node_modules` and every `node_modules` above. **It is never the `zega-server` on `PATH`.** If the package for this machine is not installed, `zega start` exits 1 naming the package and the platform (reinstall `zegadb` without `--omit=optional`). `--server <path>` runs another build, for development.

### explorer

```
zega explorer [--port 9343] [--data ./zega-data]
```

`zega explorer` runs the bundled `zega-server start` on the data directory (on a port of its own, 127.0.0.1) and serves the explorer page on 127.0.0.1:9343, then prints the address and opens nothing (a browser is yours to open). Ctrl-C stops both. It exits 1 if the database cannot start (a data directory another process holds, say; the server's own words are printed) or the port is taken. By default it prints one event, `{"event":"ready","url","data","server"}`; with `--human` the address alone on a line, and what it serves on stderr.

The page is zegadb/zega's explorer in its CLI form: the same source as the zega.dev playground, built without the website's links, sample graphs and examples, so it opens on your own database and has nothing else in it. An empty database says so and shows how to load data (Import, or a ZQL mutation); `clear` asks before it deletes anything. Writes go to the real engine in `zega-server`, so the database is persistent and the same one `zega start` serves.

Only 127.0.0.1 is served. A page of another website must not be able to drive your database through your machine, so a request must carry this server's own `Host` (against DNS rebinding), and one that can change anything must have no `Origin` or its own.

The page is vendored in `src/explorer/` (built files and `inventory.json`: the zegadb/zega commit and the SHA-256 of each file; `bun test` fails if they disagree). It is embedded in the compiled executables. To update it: commit the change in a zegadb/zega checkout, then `bun run explorer:update ../zega` here (it builds `browser/` with `npm run build:cli`, refuses a dirty checkout, and rewrites `src/explorer/`). `zega explorer --assets <dir>` serves a build of the page from a directory instead (a `browser/dist-cli` you are working on), and `--server <path>` runs another zega-server.

Two things the page still takes from the network, as the playground does: the editor (Monaco, from cdn.jsdelivr.net) and map tiles.

### zega mcp

`zega mcp` serves local Zega tools and documentation over stdio. Add it to an agent with `zega mcp config --client claude-code`, `codex`, `cursor`, `vscode`, `windsurf` or `zed`; copy the command or config it prints. For example, Claude Code can run:

```
claude mcp add --scope project zega -- zega mcp --groups docs,local
```

Use `--read-only` to remove every tool that changes data.

## develop

Bun 1.3.14 is pinned (`packageManager`, `engines`, CI).

```
bun install
bun run typecheck
bun test --timeout 600000
bun run build
```
