# API v1

Base: `https://<host>:<port>`. Todas las respuestas son JSON con claves
`snake_case` y timestamps RFC 3339 en UTC. La API es aditiva: los clientes
deben ignorar claves desconocidas.

## Autenticación

Los endpoints de datos requieren:

```http
Authorization: Bearer <token>
```

El token se obtiene una sola vez en `POST /api/v1/pair`. En M1 todos los
tokens llevan el scope `read`; `control` está reservado. Un token de un
dispositivo revocado deja de funcionar de inmediato.

## Endpoints

| Método | Ruta | Auth | Descripción |
|---|---|---|---|
| GET | `/health` | No | Liveness y versión. |
| POST | `/api/v1/pair` | No | Canjea un código por un token. Límite: 5 intentos/min por IP. |
| GET | `/api/v1/info` | Bearer | Versión, `host_id`, host, colectores y capacidades. |
| GET | `/api/v1/snapshot` | Bearer | Último snapshot completo. |
| GET | `/api/v1/processes` | Bearer | Lista de procesos paginada y ordenada. |

### `GET /health`

```json
{"status":"ok","version":"0.1.0","uptime_secs":123}
```

No consulta el sampler ni la base de datos.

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
  "capabilities": ["host_info", "cpu", "memory", "process"]
}
```

Estados de colector: `starting`, `ok`, `degraded`, `disabled`. Un colector
deshabilitado por fallos consecutivos no se reactiva hasta reiniciar el
agente.

### `GET /api/v1/snapshot`

Devuelve el snapshot completo (`snapshot_id`, `captured_at`, `host`, `cpu`,
`memory`, `gpus`, `networks`, `disks`, `batteries`, `components`, `processes`
y `extensions`). Las secciones que aún no tienen colector quedan vacías o en
`null`.

Cabeceras: `cache-control: no-store` y `x-snapshot-id`.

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
`memory_bytes`, `virtual_memory_bytes`, `start_time`, `run_time_secs` y
`executable`. `user`, `cmdline` y los campos GPU quedan en `null` en M1.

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
| 401 | Código de pairing inválido/expirado o token ausente/inválido. |
| 403 | Dispositivo revocado o scope insuficiente. |
| 404 | Ruta o dispositivo inexistente. |
| 405 | Método no soportado en la ruta. |
| 413 | Cuerpo mayor de 16 KiB. |
| 415 | `content-type` distinto de `application/json`. |
| 429 | Límite de pairing o intentos agotados. |
| 500 | Fallo interno; el detalle no expone información sensible. |

## Fuera de la API en M1

`/ready`, `/openapi.json`, SSE, `/cpu`, `/memory`, rotación de token por HTTP,
detalle de proceso y métricas de red/disco/GPU llegan en M2. La revocación de
dispositivos se hace por CLI local (`hostmetrics devices --revoke <uuid>`).
