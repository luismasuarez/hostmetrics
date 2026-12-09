# API v1

Base: `https://<host>:<port>`. Todas las respuestas son JSON con claves
`snake_case` y timestamps RFC 3339 en UTC. La API es aditiva: los clientes
deben ignorar claves desconocidas.

## Autenticación

Los endpoints de datos requieren:

```http
Authorization: Bearer <token>
```

El token se obtiene una sola vez en `POST /api/v1/pair`. Todos los tokens
llevan el scope `read`; `control` está reservado. Un token de un dispositivo
revocado deja de funcionar de inmediato.

`POST /api/v1/devices/rotate` emite un token nuevo para el dispositivo
autenticado y revoca el anterior. El token nuevo se devuelve una sola vez; las
peticiones con el token viejo pasan a responder `401`.

## Endpoints

| Método | Ruta | Auth | Descripción |
|---|---|---|---|
| GET | `/health` | No | Liveness y versión. |
| GET | `/ready` | No | `503` si no hay snapshot o está viejo. |
| GET | `/openapi.json` | No | Documento OpenAPI 3.1. |
| POST | `/api/v1/pair` | No | Canjea un código por un token. Límite: 5/min por IP. |
| GET | `/api/v1/info` | Bearer | Versión, `host_id`, host, colectores y capacidades. |
| GET | `/api/v1/snapshot` | Bearer | Último snapshot completo. |
| GET | `/api/v1/cpu` | Bearer | Sección CPU. |
| GET | `/api/v1/memory` | Bearer | Sección memoria. |
| GET | `/api/v1/gpus` | Bearer | Lista de GPUs; puede ser `[]`. |
| GET | `/api/v1/networks` | Bearer | Interfaces, totales, tasas, IPs y link speed. |
| GET | `/api/v1/disks` | Bearer | Uso, FS, tipo y E/S. |
| GET | `/api/v1/batteries` | Bearer | Baterías y UPS; puede ser `[]`. |
| GET | `/api/v1/components` | Bearer | Sensores y temperaturas; puede ser `[]`. |
| GET | `/api/v1/apps` | Bearer | Procesos agrupados por ejecutable. |
| GET | `/api/v1/processes` | Bearer | Lista paginada y ordenada. |
| GET | `/api/v1/processes/{pid}` | Bearer | Detalle de un proceso. |
| GET | `/api/v1/events` | Bearer | SSE con el snapshot actual y los posteriores. |
| POST | `/api/v1/devices/rotate` | Bearer | Rotación de token. |

### `GET /health`

```json
{"status":"ok","version":"0.1.0","uptime_secs":123}
```

No consulta el sampler ni la base de datos.

### `GET /ready`

```json
{"status":"ready","snapshot_age_secs":1}
```

Devuelve `503` con `application/problem+json` si el sampler todavía no ha
producido un snapshot o si el último tiene más de `max(3 × cadencia máxima,
10 s)` de antigüedad. Es público para sondas y orquestadores.

### `GET /openapi.json`

Sirve el mismo documento que genera `cargo xtask openapi`, con las rutas, DTOs
y esquema de seguridad `bearer_auth`. No contiene datos del host.

### `POST /api/v1/pair`

```json
{"code":"A1B2-C3D4-E5F6","device_name":"Pixel"}
```

- Código: 12 caracteres hexadecimales; se aceptan guiones y minúsculas.
- TTL: 5 minutos. Un solo uso. Cinco intentos por código.
- `device_name`: 1–64 caracteres, sin caracteres de control.
- Cuerpo máximo: 16 KiB.

Respuesta `200` (el token no se puede recuperar después):

```json
{
  "token_type": "Bearer",
  "token": "<64 hex>",
  "device": {
    "id": "<uuid>",
    "name": "Pixel",
    "scopes": ["read"],
    "created_at": "2026-12-09T00:00:00Z",
    "last_seen_at": "2026-12-09T00:00:00Z",
    "revoked_at": null
  },
  "scopes": ["read"],
  "expires_at": null
}
```

La respuesta incluye `cache-control: no-store`.

### `POST /api/v1/devices/rotate`

No lleva cuerpo. Respuesta con la misma forma que el pairing y el token nuevo.
El token anterior se marca como revocado en la misma operación. Un
dispositivo revocado responde `403`; un token inválido, `401`.

### `GET /api/v1/info`

```json
{
  "api_version": "v1",
  "service": {"name": "hostmetrics", "version": "0.1.0"},
  "host_id": "<uuid>",
  "schema_version": 1,
  "snapshot_id": 42,
  "snapshot_age_secs": 1,
  "started_at": "2026-12-09T00:00:00Z",
  "generated_at": "2026-12-09T00:00:01Z",
  "host": {
    "hostname": "host",
    "os_name": "Ubuntu",
    "os_version": "26.04",
    "kernel_version": "7.0.0",
    "arch": "x86_64",
    "uptime_secs": 3600,
    "boot_time": "2026-12-08T23:00:00Z"
  },
  "collectors": [
    {
      "id": "cpu",
      "version": "0.1.0",
      "interval_ms": 1000,
      "status": "ok",
      "consecutive_failures": 0,
      "last_error": null,
      "last_success": "2026-12-09T00:00:01Z"
    }
  ],
  "capabilities": ["host_info", "cpu", "memory", "process", "app", "gpu", "network", "disk", "battery", "component"]
}
```

Estados de colector: `starting`, `ok`, `degraded`, `disabled`. Un colector
deshabilitado por fallos consecutivos no se reactiva hasta reiniciar el
agente.

### `GET /api/v1/snapshot`

Devuelve el snapshot completo (`snapshot_id`, `captured_at`, `host`, `cpu`,
`memory`, `gpus`, `networks`, `disks`, `batteries`, `components`, `processes`,
`apps` y `extensions`). Las secciones sin colector quedan vacías o en `null`.
`apps` es aditivo y `schema_version` sigue en `1`.

Cabeceras: `cache-control: no-store` y `x-snapshot-id`.

### Endpoints por sección

`/cpu`, `/memory`, `/gpus`, `/networks`, `/disks`, `/batteries`,
`/components` y `/apps` devuelven exactamente la sección correspondiente del
último snapshot. Si el colector está deshabilitado, `/cpu` y `/memory`
devuelven `null`; las listas devuelven `[]`. Todas las respuestas llevan
`cache-control: no-store`.

`/apps` ordena por CPU descendente, memoria descendente y `id` ascendente.
Cada entrada incluye `id` estable, nombre, ejecutable, PIDs ordenados, número
de procesos, CPU y memoria agregadas. La app no recibe iconos.

### `GET /api/v1/processes`

| Parámetro | Valores | Default |
|---|---|---|
| `sort` | `cpu`, `memory`, `pid`, `name` | `cpu` |
| `limit` | 1–200 | 50 |
| `offset` | entero ≥ 0 | 0 |

`cpu` y `memory` ordenan de mayor a menor; `pid` y `name`, de menor a mayor.
`total` es el número de procesos del snapshot, no el tamaño de la página.

```json
{"total": 250, "offset": 0, "limit": 50, "items": [{"pid": 1, "name": "systemd", "...": "..."}]}
```

Los procesos exponen `pid`, `parent_pid`, `name`, `status`, `cpu_percent`,
`memory_bytes`, `virtual_memory_bytes`, `start_time`, `run_time_secs`,
`executable`, `user`, `cmdline`, `gpu_percent` y `gpu_memory_bytes`. `user` y
`cmdline` dependen de la política de privacidad (ver abajo). Los campos GPU de
proceso quedan en `null` en v1.

### `GET /api/v1/processes/{pid}`

Devuelve el objeto de proceso o `404` con problem details si el PID no está en
el snapshot actual.

### `GET /api/v1/events`

Stream SSE con `Authorization: Bearer`. El primer evento es el snapshot actual
y después se emite un evento por cada snapshot nuevo:

```text
event: snapshot
data: {"schema_version":1,"snapshot_id":42,...}

```

- `KeepAlive` cada 15 s con el texto `keep-alive`.
- `cache-control: no-store`.
- Un cliente lento no bloquea al sampler: cada conexión consume su propio
  `watch::Receiver` y el sampler sigue publicando.

## Privacidad

La sección `[privacy]` del TOML decide qué campos opcionales se exponen:

| Campo | Default | Efecto |
|---|---|---|
| `redact_cmdline` | `true` | `cmdline` de procesos en `null`. |
| `redact_users` | `true` | `user` de procesos en `null`. |
| `redact_ips` | `false` | `ip_addresses` vacío. |
| `redact_macs` | `true` | `mac_address` en `null`. |

La redacción se aplica en los colectores, así que afecta por igual a
`/snapshot`, SSE y los endpoints por sección. Requiere reiniciar el daemon.

## Errores

Todos los errores de la API usan `application/problem+json` (RFC 9457):

```json
{
  "type": "urn:hostmetrics:problem:unauthorized",
  "title": "Unauthorized",
  "status": 401,
  "detail": "missing or invalid bearer token",
  "request_id": "8f14e45f-ea0f-4b2a-9d1a-1e4f2b0c9a77"
}
```

El mismo identificador se devuelve en `x-request-id`. Los 401 incluyen
`www-authenticate: Bearer`.

| Estado | Uso |
|---|---|
| 400 | JSON o parámetros inválidos. |
| 401 | Código de pairing inválido/expirado o token ausente/inválido/revocado. |
| 403 | Dispositivo revocado o scope insuficiente. |
| 404 | Ruta o proceso inexistente. |
| 405 | Método no soportado en la ruta. |
| 413 | Cuerpo mayor de 16 KiB. |
| 415 | `content-type` distinto de `application/json`. |
| 429 | Límite de pairing o intentos agotados. |
| 500 | Fallo interno; el detalle no expone información sensible. |
| 503 | `/ready` sin snapshot fresco. |

## Fuera de v1

Quedan fuera de la v1: historial/time-series, Prometheus, Web UI, control de
procesos, métricas GPU por proceso, compresión y soporte de Windows/macOS. M3
añadió packaging, builds musl, hardening y verificación; no amplió la API.
