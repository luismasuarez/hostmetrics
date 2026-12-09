# Hostmetrics

Agente headless en Rust que expone métricas de un host Linux a una app Android
Kotlin/Compose mediante HTTPS con pairing y tokens.

**Estado:** M2 completado (2026-12-09). Vertical slice operativo con todos los
colectores Linux, SSE, OpenAPI 3.1, rotación de token y política de redacción.

## Qué incluye M2

- Colectores de red (tasas, IPs, MACs, link speed), discos (`/proc/diskstats`
  sin doble conteo de particiones), GPU, componentes/temperaturas y batería
  (`/sys/class/power_supply`).
- Agrupación de apps por ejecutable en el mismo barrido de procesos; campo
  `apps` aditivo en el snapshot y `GET /api/v1/apps` ordenado.
- API aditiva: `/ready`, `/openapi.json`, `/cpu`, `/memory`, `/gpus`,
  `/networks`, `/disks`, `/batteries`, `/components`, `/apps`,
  `/processes/{pid}`, `/events` (SSE) y `POST /devices/rotate`.
- OpenAPI 3.1 generado desde el código con `utoipa`; `cargo xtask openapi
  --check` como gate.
- Política `[privacy]` configurable con defaults seguros: cmdline y usuarios
  ocultos, IPs visibles para diagnóstico, MACs ocultas.
- Rotación de token con revocación atómica del anterior y auditoría
  `token_rotated`.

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
- Unidad systemd base en `packaging/systemd/`.## Inicio rápido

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
curl -sk https://127.0.0.1:7878/ready
curl -sk https://127.0.0.1:7878/openapi.json
curl -sk -H "Authorization: Bearer <token>" https://127.0.0.1:7878/api/v1/snapshot
curl -sk -H "Authorization: Bearer <token>" https://127.0.0.1:7878/api/v1/apps
curl -skN -H "Authorization: Bearer <token>" https://127.0.0.1:7878/api/v1/events
```

`/ready` responde `503` mientras no haya un snapshot fresco. `/events` es un
stream SSE: deja la conexión abierta para recibir el snapshot actual y los
siguientes.

El servidor escucha solo en loopback por defecto. Para LAN o VPN ejecuta
`hostmetrics init --lan --force` (o pon `server.lan = true` en el TOML) y
reinicia el daemon. El certificado autofirmado no cambia mientras exista
`data/tls/`; si se regenera, hay que volver a hacer pairing.

## Documentación

- Plan y decisiones: [ROADMAP.md](ROADMAP.md)
- Contrato HTTP: [docs/api.md](docs/api.md)
- Operación, archivos y systemd: [docs/operations.md](docs/operations.md)
- ADRs: [docs/decisions](docs/decisions)
- OpenAPI generado: [openapi/openapi.json](openapi/openapi.json)

## Gates

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo deny check
cargo audit
cargo xtask openapi --check
npx --yes @redocly/cli@latest lint openapi/openapi.json
```

## Licencia

MIT OR Apache-2.0. No contiene código de GNOME Resources; solo se usa como
referencia de UX.
