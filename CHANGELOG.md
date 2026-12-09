# Changelog

Todos los cambios relevantes se documentan aquí. El formato sigue
[Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

#### M1 — vertical slice (2026-12-09)

- `hostmetrics-core`: sampler en hilo dedicado, cadencia por colector,
  backoff exponencial 1 s → 60 s, desactivación tras 10 fallos, aislamiento
  de pánicos, fusión de secciones por capacidad y canal `watch` de solo
  lectura.
- `hostmetrics-collectors`: colectores de host, CPU (global, por núcleo,
  frecuencia y load average), memoria (con caché, buffers y swap desde
  `/proc/meminfo`) y procesos (estado normalizado, CPU, RSS, VSZ, ejecutable).
- `hostmetrics-auth`: pairing de 48 bits con HMAC-SHA256, TTL de 5 minutos y
  5 intentos; tokens opacos de 32 bytes con SHA-256 en reposo; scopes y
  verificación por digest; rate limit de pairing por IP con `governor`.
- `hostmetrics-storage`: repositorios redb para `devices`, `tokens`, `pairing`
  y `meta`, identificador de host estable y audit log JSONL con permisos
  `0600`.
- `hostmetrics-server`: TLS autofirmado ECDSA P-256 con SANs de hostname,
  loopback e IPs locales; router axum con bearer auth; `/health`,
  `/api/v1/pair`, `/api/v1/info`, `/api/v1/snapshot` y
  `/api/v1/processes`; errores RFC 9457 con `request_id`, límite de cuerpo de
  16 KiB y `cache-control: no-store`.
- `hostmetrics-daemon`: CLI `init`, `run`, `pair` y `devices`; configuración
  TOML con `deny_unknown_fields`; socket Unix de administración local;
  logging JSON; apagado ordenado con drenaje de 10 s.
- Empaquetado base: unidad systemd y usuario de sistema.
- Documentación: contrato de API, guía de operación y ADR-0002/0003.
- Tests de sampler (pánicos, backoff, desactivación), auth (HMAC, intentos,
  expiración, revocación), storage (redb, permisos), API (pairing, bearer,
  RFC 9457, paginación, rate limit) y TLS (generación, recarga, permisos).

#### M0 — workspace (2026-12-08)

- Workspace Rust con `hostmetrics-model`, `hostmetrics-plugin-api`,
  `hostmetrics-test-support` y stubs de los crates restantes.
- Modelo puro de snapshots, métricas, procesos, apps y capacidades.
- SPI de colectores con `Collector`, `CollectorMetadata` y `SnapshotBuilder`.
- CI de GitHub Actions, `cargo-deny`, `cargo-audit` y ADR-0001.
- Gates M0 verdes: `fmt`, `clippy -D warnings`, `test`, `deny` y `audit`.

### Security

- Códigos de pairing y tokens nunca se guardan en claro.
- Archivos de configuración, base de datos, audit, clave y socket con permisos
  de propietario; directorios `0700`.
- Servidor en loopback por defecto; `lan = true` es un opt-in explícito.
- Administración remota ausente: pairing y revocación solo por CLI local.

### Gates

- M1 verde (2026-12-09): `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  `cargo test --workspace --all-features`, `cargo deny check`, `cargo audit`.
