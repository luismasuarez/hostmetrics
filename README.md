# Hostmetrics

Agente headless en Rust que expone métricas de un host Linux a una app Android
Kotlin/Compose mediante HTTPS con pairing y tokens.

**Estado:** M1 completado (2026-12-09). Vertical slice operativo: sampler,
colectores de CPU/memoria/procesos, pairing y tokens, almacenamiento redb, TLS
autofirmado y API base.

## Qué incluye M1

- Sampler en hilo dedicado con cadencia por colector, backoff exponencial
  (1 s → 60 s), aislamiento de pánicos y canal `watch` de solo lectura.
- Colectores de host, CPU, memoria (con `/proc/meminfo`) y procesos.
- Pairing con código de 48 bits, HMAC-SHA256 en reposo, TTL de 5 minutos y 5
  intentos; tokens opacos de 32 bytes guardados como SHA-256.
- Almacenamiento redb (`devices`, `tokens`, `pairing`, `meta`) y audit log
  JSONL con permisos `0600`.
- Servidor HTTPS con certificado autofirmado ECDSA P-256, SANs de hostname,
  loopback e IPs locales.
- API `/health`, `/api/v1/pair`, `/api/v1/info`, `/api/v1/snapshot` y
  `/api/v1/processes`, con errores RFC 9457 y `request_id`.
- CLI `init`, `run`, `pair` y `devices`, configuración TOML y apagado ordenado.
- Unidad systemd base en `packaging/systemd/`.

## Inicio rápido

```bash
cargo build -p hostmetrics-daemon

D=/tmp/hostmetrics-demo
BIN=./target/debug/hostmetrics

$BIN --config "$D/config.toml" init --data-dir "$D/data" --port 7878
$BIN --config "$D/config.toml" run
```

En otra terminal, crea el código y canjéalo por un token:

```bash
$BIN --config "$D/config.toml" pair
# Pairing code: XXXX-XXXX-XXXX

curl -sk -X POST https://127.0.0.1:7878/api/v1/pair \
  -H 'content-type: application/json' \
  -d '{"code":"XXXX-XXXX-XXXX","device_name":"Pixel"}'
# {"token_type":"Bearer","token":"<64 hex>","device":{...},"scopes":["read"],...}

curl -sk https://127.0.0.1:7878/health
curl -sk -H "Authorization: Bearer <token>" https://127.0.0.1:7878/api/v1/snapshot
```

El servidor escucha solo en loopback por defecto. Para LAN o VPN ejecuta
`hostmetrics init --lan --force` (o pon `server.lan = true` en el TOML) y
reinicia el daemon. El certificado autofirmado no cambia mientras exista
`data/tls/`; si se regenera, hay que volver a hacer pairing.

## Documentación

- Plan y decisiones: [ROADMAP.md](ROADMAP.md)
- Contrato HTTP: [docs/api.md](docs/api.md)
- Operación, archivos y systemd: [docs/operations.md](docs/operations.md)
- ADRs: [docs/decisions](docs/decisions)

## Gates

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo deny check
cargo audit
```

## Licencia

MIT OR Apache-2.0. No contiene código de GNOME Resources; solo se usa como
referencia de UX.
