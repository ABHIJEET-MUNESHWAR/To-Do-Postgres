# Design doc — todo-postgres

## Goals

- Production-grade backend with observability, caching, CI, migrations, tests, and deployment manifests.
- Show Staff-level trade-offs: indexing, pooling, caching, metrics, safe migrations, rollouts.

## Traffic & capacity assumptions

- Baseline: 100 RPS; burst to 1k RPS. DB single instance: tune pool size ~ (#cpu * 2), use read-replicas for scaling.

## Schema & indexes

- composite index on (completed, created_at DESC) to accelerate filtering by completion.
- created_at index for sorting.

## Read/Write pattern (CQRS-lite)

- Single write model (Postgres) and cached read-side for first-page hot reads (Redis).
- Evict cache on writes/updates/deletes. For scale, push change events to Kafka and have separate read-rebuilder
  service.

## Observability

- tracing spans for DB + HTTP.
- /metrics Prometheus endpoint (counters/histograms).
- OTLP exporter optional.

## Migrations & zero-downtime

- Use `sqlx` migrations or `refinery` + online-safe migrations.
- For schema changes: add columns with default NULL, backfill, then set NOT NULL. Avoid long running transactions during
  migration.

## Deployment

- Docker image + k8s manifests; use rolling updates with readiness probes.
- DB: multi-AZ with read-replicas; use a connection proxy (pgbouncer) to limit connections.

## Testing

- Unit tests for service logic (mock repo).
- Integration tests running against ephemeral Postgres (CI or testcontainers).
- Benchmarks with criterion.

## Security

- Parameterized queries via sqlx compiled queries.
- Add authentication layer (JWT) in front of handlers (auth.rs stub included).

## Next steps:

- Add Kafka for eventing and a read-rebuilder microservice (node for CQRS).
- Add chaos experiments (simulated failover, network partitions).
