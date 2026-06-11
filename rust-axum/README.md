# Rust + Axum on Lumin

A minimal [Axum](https://github.com/tokio-rs/axum) web service shipping
**logs** and **metrics** to [Lumin](https://getlumin.dev) — without any
Lumin SDK or HTTP client in your code.

How it works:

- The app writes structured JSON logs to **stdout** via
  [`tracing-subscriber`](https://docs.rs/tracing-subscriber).
- The app exposes `/metrics` in Prometheus format via
  [`axum-prometheus`](https://crates.io/crates/axum-prometheus).
- `lumin-agent` runs as a sidecar, reads the container's stdout via the
  Docker API, and scrapes `/metrics` on the same interval. The agent
  is the only component that knows your `LUMIN_API_KEY`.

That's it. Your app code has zero coupling to Lumin.

## Running

```bash
cp .env.example .env
# edit .env and set LUMIN_API_KEY (Settings -> API keys -> Mint, kind = priv)
docker compose up --build
```

Hit the demo routes:

```bash
curl http://localhost:8080/
curl http://localhost:8080/users/42
curl http://localhost:8080/boom      # returns 500 -> shows up on http.errors
```

Open Lumin and you should see:

- **Logs page** — JSON lines from the demo, with `level`, `service=axum-demo`,
  and the structured fields (`user_id`, `route`, etc.) captured as
  attributes you can filter on.
- **Metrics page** — `http.requests`, `http.latency_ms`, and `http.errors`
  series populated. The canned KPIs / latency distribution / top routes
  tables light up.

## What the labels do

The `axum-demo` service in `docker-compose.yml` carries four Lumin labels:

| Label                          | Effect                                                     |
| ------------------------------ | ---------------------------------------------------------- |
| `lumin.logs=true`              | Agent tails this container's stdout / stderr to `/v1/logs`.|
| `lumin.service=axum-demo`      | Overrides the `service` field on emitted rows (default: container name). |
| `lumin.metrics=true`           | Agent scrapes this container's `/metrics` endpoint.        |
| `lumin.metrics.port=8080`      | Port the agent connects to for `/metrics`. **Required when `lumin.metrics=true`.** |
| `lumin.metrics.framework=axum` | Picks the `axum` normalizer in the agent: rewrites `axum_http_requests_total` & friends to the canonical `http.*` series the Metrics page is wired to. |

`lumin.metrics.path` defaults to `/metrics`; set it if you expose Prometheus
on a different path.

## Adapting this to your own service

Two files matter; copy them into your project:

1. **`src/main.rs`** — the `tracing-subscriber::fmt().json()` setup and the
   `PrometheusMetricLayer::pair()` wiring on the Axum `Router`. Routes are
   your own; the layer + the `/metrics` handler are the only bits you need
   to keep.
2. **`docker-compose.yml`** — the three Lumin services (`axum-demo` here,
   `lumin-docker-proxy`, `lumin-agent`) and the labels on your own app
   service.

You do **not** need to ship the `Dockerfile` — substitute your own image
and keep the labels.

### Custom business metrics

`axum-prometheus` records into the [`metrics`](https://crates.io/crates/metrics)
facade, so you can emit your own counters / gauges / histograms from anywhere:

```rust
use metrics::counter;

counter!("orders_total", "region" => "eu").increment(1);
```

These pass through the agent's generic fallback — they'll appear in the
Metrics page under their own name (here, `orders_total`) without any
extra configuration.

### Custom log fields

`tracing` fields go into the row's `attributes` JSON. You can filter on
them in the Logs page (`user_id:42`, `route:/users/:id`, ...).

```rust
use tracing::info;

info!(user_id = %id, plan = "pro", "checkout completed");
```

## Why no SDK?

Lumin's model is **agent-only**: one sidecar reads from the Docker API
and ships everything. Your app stays clean — no client library to
upgrade, no API key to plumb through your code, no in-process HTTP
client competing with your real traffic. The agent batches, retries,
and applies backpressure on your behalf.

If you're using a stack where the agent doesn't run alongside (a
serverless function, a hosted runtime, a browser app), Lumin's
HTTP ingest endpoints are documented at <https://getlumin.dev/docs>.
