# Lumin Examples

Drop-in [docker compose](https://docs.docker.com/compose/) examples for
shipping logs and metrics to [Lumin](https://getlumin.dev) from common
application stacks.

Each example follows the same shape: your service stays clean, and a
sidecar `lumin-agent` reads everything it needs through a hardened
Docker socket proxy. No SDKs, no API keys in your app code.

## Available stacks

| Stack          | Signals       | Path                          |
| -------------- | ------------- | ----------------------------- |
| Rust + Axum    | logs, http.\* | [`rust-axum/`](./rust-axum)   |

## How the agent-only model works

```
┌─────────────┐  stdout (JSON)   ┌──────────────┐  /v1/logs
│ your-app    │ ───────────────► │              │ ─────────────►  Lumin
│             │                  │ lumin-agent  │  /v1/metrics
│ :8080       │ ◄─── /metrics ── │              │ ─────────────►
└─────────────┘                  └──────────────┘
                                        ▲
                                        │ Docker API (read-only,
                                        │ allow-listed)
                                 ┌──────────────────┐
                                 │ docker-socket-   │
                                 │ proxy            │
                                 └──────────────────┘
```

You add a few labels to your service in `docker-compose.yml`:

- `lumin.logs=true` — tail stdout / stderr
- `lumin.metrics=true` + `lumin.metrics.port=<port>` — scrape `/metrics`
- `lumin.metrics.framework=<stack>` — pick the right normalizer so the
  canonical `http.requests` / `http.latency_ms` / `http.errors` series
  populate the Metrics page

That's the entire integration surface. See each subdirectory's README
for the full label list and adaptation notes.
