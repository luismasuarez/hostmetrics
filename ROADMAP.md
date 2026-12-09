# Deep Plan — Hostmetrics (Phase A)

> **Estado:** Phase A cerrada. Phase B: **M0 completado** (2026-12-08), **M1 completado** (2026-12-09), **M2 completado** (2026-12-09), **M3 completado** (2026-12-09), **M4 completado** (2026-12-09), **M5 completado** (2026-12-09, v0.1.0) y **M6 completado** (2026-12-09, v0.2.0).
> **Fecha:** 2026-12-09
> **Carpeta:** `/home/luisma/dev/active/hostmetrics`
> **Nota:** el plan nació como “Hostscope”; el nombre definitivo es **Hostmetrics**.

## 1. Objetivo

Agente headless en **Rust** que se instala en un host Linux, muestrea CPU, memoria, GPU, red, discos, batería, componentes, procesos y apps agrupadas con la misma jerarquía de información que Resources, y lo expone por HTTPS con pairing y tokens a una app **Android Kotlin/Compose**. Sin copiar código GPL de Resources; solo se usa como referencia de UX.

## 2. Decisiones congeladas

| Decisión | Valor |
|---|---|
| Cliente Android | Kotlin + Jetpack Compose |
| Plataforma v1 | Linux x86_64 y aarch64 |
| Acceso | LAN o VPN (Tailscale/WireGuard); sin exposición directa a internet |
| Modo | Read-only; sin matar procesos ni administración remota |
| Nombre | **Hostmetrics** |
| CI | GitHub Actions |
| Licencia | MIT OR Apache-2.0 |
| API | `/api/v1`, aditiva; ruptura → `/api/v2` |
| Almacenamiento | redb embebido + audit JSONL |
| TLS | Certificado autofirmado + pinning; `tls-rustls-ring` |

**Fuera de v1:** Windows/macOS, control de procesos, flota multi-host, plugins dinámicos/WASM, Web UI, historial/time-series, Prometheus, mDNS, Docker, OAuth/OIDC, mTLS, CORS, compresión.

## 3. Arquitectura

Monolito modular con arquitectura hexagonal (puertos y adaptadores), un solo binario, sin microservicios.

```
hostmetrics-daemon (composition root: CLI, config, systemd, señales)
├─ hostmetrics-server   (axum, auth, SSE, TLS, OpenAPI)
├─ hostmetrics-core     (sampler, registry, policy, apps)
├─ hostmetrics-collectors (sysinfo + parsers Linux)
├─ hostmetrics-auth     (pairing, tokens, scopes)
├─ hostmetrics-storage  (redb, audit JSONL)
├─ hostmetrics-plugin-api (Collector SPI)
├─ hostmetrics-model    (tipos puros)
└─ hostmetrics-test-support
```

Dirección de dependencias: `model ← plugin-api ← core/collectors`; `model ← auth ← storage`; `core/auth/storage ← server`; todo ← `daemon`.

**Stack:** Rust 1.100.0, edition 2024, MSRV 1.95; axum 0.8.9; axum-server 0.9.2; tokio 1.54.1; sysinfo 0.40.5; utoipa 6.0.0 + utoipa-axum 0.3.0; redb 5.0.1; rcgen 0.14.12; governor 0.10.4.

**Alternativas descartadas:** forkear Resources (GPL + GTK escritorio), Go + Glances (runtime Python), microservicios, JWT, mTLS obligatorio, SQLite, `nvml-wrapper` (sysinfo ya expone GPU), `figment`, plugins dinámicos en v1.

## 4. Bloques funcionales

| Bloque | Responsabilidad | Decisión clave |
|---|---|---|
| **B0 Workspace** | 9 crates + `xtask`, lints, CI, deny/audit | `unsafe_code = "forbid"`; `unwrap_used`/`expect_used` deny en libs |
| **B1 Modelo** | `Snapshot`, `HostInfo`, CPU, memoria, GPU, red, discos, batería, componentes, procesos, apps, capacidades | Tipos puros, sin I/O; porcentajes válidos y bytes saturantes |
| **B2 Plugin SPI** | `Collector`, metadata, `SnapshotBuilder`, errores, `PLUGIN_API_VERSION = 1` | Strategy + Registry + Builder; extensiones en `Snapshot.extensions` |
| **B3 Core** | Sampler en hilo dedicado, cadencias, backoff, aislamiento de pánicos, política de visibilidad, agrupación de apps | Observer (`watch`), circuit breaker por colector |
| **B4 Colectores** | CPU/mem/host/load, procesos, discos, red, GPU, componentes, batería | sysinfo 0.40 + parsers Linux (`/proc/meminfo`, `/proc/diskstats`, `/sys/class/power_supply`) |
| **B5 Apps** | Agrupa procesos por ejecutable/nombre; suma CPU/mem/GPU y PIDs | `GET /api/v1/apps`; sin iconos en v1 |
| **B6 Auth** | Código de pairing, tokens, scopes, expiración, rotación, revocación | Código 48 bits, TTL 5 min, 5 intentos; token 32 bytes; SHA-256 en reposo |
| **B7 Storage** | Tablas redb `devices`, `tokens`, `pairing`, `meta`; audit JSONL | Repositorios; schema version; permisos 0600 |
| **B8 TLS** | Certificado autofirmado P-256, SANs, fingerprint | `rcgen` + `RustlsConfig::from_pem`; regenerar exige re-pair |
| **B9 API** | axum, DTOs, RFC 9457, bearer auth, SSE, OpenAPI 3.1, límites | `/api/v1/*`, `/health`, `/ready`, `/openapi.json` |
| **B10 Config/CLI** | TOML con `deny_unknown_fields`, overrides, `init/run/pair/devices/tls/config` | Validación al arrancar; admin solo local |
| **B11 Daemon** | Wiring, tracing JSON, señales, shutdown ordenado | `SIGTERM`/`SIGINT`; deadline 10 s; parar sampler; flush audit |
| **B12 Packaging** | systemd, sysusers, tmpfiles, `.deb`, builds musl | `StateDirectory`, hardening, `systemd-analyze security` |
| **B13 Android** | Contrato de cliente: QR, pinning, token, pantallas, SSE/polling | Implementado en M4; sin multi-host ni control |

**Cadencias por defecto:** CPU/memoria/red 1 s; GPU/procesos 2 s; discos/componentes 5 s; batería 10 s. Configurables.

**Aislamiento:** backoff 1→60 s y desactivación tras 10 fallos consecutivos; estado en `/info`; un pánico no tumba el sampler.

**GPU:** `sysinfo::Gpus` da uso, memoria, vendor, modelo y PCI. Temperatura/potencia quedan `null` en v1.

## 5. Modelo de plugins

1. **Compilación (v1):** un crate implementa `Collector` y se registra explícitamente en el composition root. Sin `inventory`/linker magic.
2. **Configuración (v1):** habilitar/cadencia por colector, redacción de cmdline/usuarios/IPs/MACs, límites de procesos y extensiones.
3. **Runtime (diferido):** sidecar JSON-RPC por Unix socket, sin ABI dinámica. WASM solo si se necesita código no confiable.

`hostmetrics-plugin-api` empieza en `0.1.0`; pasa a `1.0.0` con el primer plugin externo. Cambios incompatibles suben versión mayor. La app ignora secciones desconocidas.

## 6. API v1

| Método | Ruta | Auth | Notas |
|---|---|---|---|
| GET | `/health` | No | Liveness mínimo |
| GET | `/ready` | No | 503 si el snapshot está viejo |
| GET | `/openapi.json` | No | Sin datos sensibles |
| POST | `/api/v1/pair` | No | Rate limit 5/min por IP |
| GET | `/api/v1/info` | Bearer | Versión, host_id, colectores y capacidades |
| GET | `/api/v1/snapshot` | Bearer | CPU, memoria, GPU, red, discos, batería, componentes |
| GET | `/api/v1/cpu` | Bearer | — |
| GET | `/api/v1/memory` | Bearer | Incluye cached/buffers/SReclaimable en Linux |
| GET | `/api/v1/gpus` | Bearer | Puede ser `[]` |
| GET | `/api/v1/networks` | Bearer | Totales, tasas, IPs, link speed |
| GET | `/api/v1/disks` | Bearer | Uso, FS, removable, I/O |
| GET | `/api/v1/batteries` | Bearer | — |
| GET | `/api/v1/components` | Bearer | Temperaturas |
| GET | `/api/v1/apps` | Bearer | Agrupación por ejecutable |
| GET | `/api/v1/processes` | Bearer | `sort`, `limit`, `offset`; máx. 200 |
| GET | `/api/v1/processes/{pid}` | Bearer | Detalle |
| GET | `/api/v1/events` | Bearer | SSE, último snapshot |
| POST | `/api/v1/devices/rotate` | Bearer | Rotación de token |

**Auth:** `Authorization: Bearer <token>`; scopes `read` en v1; `control` reservado. Errores `application/problem+json` (RFC 9457) con `request_id`. `snake_case` en JSON; timestamps RFC 3339 UTC.

**Implementado en M1:** `GET /health`, `POST /api/v1/pair`, `GET /api/v1/info`, `GET /api/v1/snapshot` y `GET /api/v1/processes` con `sort`, `limit` y `offset`.

**Implementado en M2:** el resto de la tabla: `/ready`, `/openapi.json`,
`/cpu`, `/memory`, `/gpus`, `/networks`, `/disks`, `/batteries`,
`/components`, `/apps`, `/processes/{pid}`, SSE `/events` y
`POST /api/v1/devices/rotate`. El snapshot incorpora `apps` de forma aditiva.

**Pairing:** `hostmetrics pair` genera código `XXXX-XXXX-XXXX`, TTL 5 min, 5 intentos, un solo uso; guarda HMAC-SHA256. QR: `{v, url, fingerprint_sha256, code}`. El servidor devuelve el token una sola vez; la app lo guarda en Keystore.

**TLS:** bind localhost por defecto; `--lan` explícito. SANs: hostname, `localhost`, loopback y todas las IPs locales al generar. Si se regenera el certificado, hay que re-pair.

## 7. Seguridad y licencia

- Rate limit en `/pair`, body limit 16 KiB, timeouts, sin shell, sin rutas arbitrarias.
- Redacción configurable de cmdline/usuarios/IPs/MACs.
- Admin solo por CLI local; nada de administración remota.
- systemd: usuario dedicado, `ProtectSystem=strict`, `NoNewPrivileges`, `PrivateTmp`, `RestrictAddressFamilies`, `CapabilityBoundingSet=`.
- Auditoría JSONL: pairing, fallos de auth, rotación y revocación.
- OWASP API Top 10 2023 cubierto en API2/3/4/5/8/9; SSRF no aplica.
- **Licencia:** MIT OR Apache-2.0. Sin código de Resources; solo referencia visual/UX. `cargo-deny` con allowlist permisiva.

## 8. Roadmap

| Fase | Entregable | Gate |
|---|---|---|
| **M0** ✅ | Workspace, lints, CI, `model`, `plugin-api`, `test-support`, `xtask`, ADRs 0001 | `fmt`, `clippy -D warnings`, `test`, `deny`, `audit` (verde 2026-12-08) |
| **M1** ✅ | Sampler + colectores CPU/mem/procesos + auth/pairing + redb + TLS + API `/health`/`/info`/`/snapshot`/`/processes` + CLI + systemd | Flujo real: `init → run → pair → curl` con token; tests de auth/TLS (verde 2026-12-09) |
| **M2** ✅ | Red/discos/GPU/componentes/batería/apps + SSE + OpenAPI + política de redacción + audit + docs | Paridad de datos Linux; OpenAPI lint; SSE; tests de contrato (verde 2026-12-09) |
| **M3** ✅ | Packaging `.deb`, builds musl x86_64/aarch64, hardening, benches, fuzz, docs de operaciones | `systemd-analyze security` 1.9, `testssl.sh`, benchmarks, `.deb` reproducible; cross-build y fuzz en CI (verde local 2026-12-09) |
| **M4** ✅ | App Android Kotlin/Compose | Vertical slice contra el contrato v1; pairing/pinning/Keystore, SSE con polling de respaldo, 19 tests y build en CI (verde 2026-12-09) |
| **M5** ✅ | Release v0.1.0 | R8+firma, workflow de release por tag, binarios musl, `.deb`, APK/AAB, `SHA256SUMS`, docs y ADR (verde 2026-12-09) |
| **M6** ✅ | Onboarding QR-first | `pair` con QR por defecto y `onboard` en un comando; 3 pasos de puesta en marcha (verde 2026-12-09) |

**M0 completado (2026-12-08):**

- Workspace con 9 crates + `xtask`; `model`, `plugin-api` y `test-support` implementados; el resto son stubs documentados.
- `Snapshot`, métricas, procesos, apps, capacidades y validación de invariantes.
- `Collector`, `CollectorMetadata`, `SnapshotBuilder`, errores y `PLUGIN_API_VERSION`.
- CI de GitHub Actions, `deny.toml`, `cargo-audit`, ADR-0001.
- Gates verdes: `cargo fmt --all --check`, `cargo clippy ... -D warnings`, `cargo test --workspace --all-features`, `cargo deny check`, `cargo audit`.

**M1 completado (2026-12-09):**

- `core`: sampler en hilo dedicado, schedule por colector, backoff 1→60 s, desactivación tras 10 fallos, aislamiento de pánicos, fusión por capacidades y `watch` de solo lectura.
- `collectors`: host, CPU, memoria (con caché/buffers/swap desde `/proc/meminfo`) y procesos con `sysinfo` 0.40.5.
- `auth`: pairing con HMAC-SHA256, tokens opacos con SHA-256 en reposo, scopes `read`, rate limit por IP y revocación por dispositivo.
- `storage`: redb (`devices`, `tokens`, `pairing`, `meta`), `host_id` estable y audit JSONL `0600`.
- `server`: TLS autofirmado P-256 con SANs, bearer auth, endpoints M1, RFC 9457 con `request_id`, límite de cuerpo 16 KiB.
- `daemon`: CLI `init/run/pair/devices`, TOML validado, socket local de administración, logs JSON y apagado ordenado.
- Empaquetado base systemd/sysusers; documentación de API, operación y ADR-0002/0003.
- Flujo verificado en el host real: `init → run → pair → POST /api/v1/pair → GET /api/v1/snapshot|info|processes` con token; auditoría y limpieza del socket al recibir `SIGTERM`.
- Gates verdes: `cargo fmt --all --check`, `cargo clippy ... -D warnings`, `cargo test --workspace --all-features`, `cargo deny check`, `cargo audit`.

**M2 completado (2026-12-09):**

- `model`/`plugin-api`/`core`: `apps` aditivo en `Snapshot`, `set_apps` y
  fusión por `Capability::App`; schema sigue en `1`.
- `collectors`: red (tasas, IPs, MACs, link speed), discos con
  `/proc/diskstats` sin doble conteo, GPU, componentes y batería desde sysfs;
  agrupación de apps en el barrido de procesos.
- `auth`/`storage`: rotación de token con revocación masiva de tokens del
  dispositivo en redb.
- `server`: `/ready`, `/openapi.json`, endpoints por sección, `/apps`,
  `/processes/{pid}`, SSE con `watch` + `tokio-stream` y
  `POST /api/v1/devices/rotate`.
- OpenAPI 3.1 determinista con `utoipa` + `utoipa-axum`, `cargo xtask openapi`
  y `--check`; CI verifica la deriva.
- Política `[privacy]` en TOML aplicada en los colectores: cmdline y usuarios
  ocultos, IPs visibles, MACs ocultas.
- ADR-0004 (apps), ADR-0005 (OpenAPI) y ADR-0006 (privacidad).
- Tests: 126 en total, incluidos parsers con fixtures, SSE, rotación,
  redacción y contrato de endpoints.
- Flujo real verificado en el host: `init → run → pair → GET` de todas las
  secciones, `/ready`, `/openapi.json` y SSE; auditoría `token_rotated`.
- Gates verdes: `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  `cargo test --workspace --all-features`, `cargo deny check`, `cargo audit`,
  `cargo xtask openapi --check` y `npx @redocly/cli lint openapi/openapi.json`.

**M3 completado (2026-12-09):**

- `packaging/debian/`: `.deb` reproducible con `dpkg-deb`, binario musl,
  unidad systemd, `sysusers.d`, `tmpfiles.d`, conffile, scripts de
  mantenimiento y documentación. El `postinst` inicializa estado sin reescribir
  el conffile y no habilita el servicio.
- `packaging/systemd/hostmetrics.service`: hardening con
  `ProtectKernel*`, `ProtectClock`, `ProtectControlGroups`,
  `SystemCallFilter=@system-service`, sin capacidades. Exposición **1.9 (OK)**
  en `systemd-analyze security --offline=yes`; sin `PrivateDevices`,
  `ProtectProc` ni `ProcSubset` para no cegar GPU, procesos ni `/proc/stat`.
- Builds musl `x86_64-unknown-linux-musl` y
  `aarch64-unknown-linux-musl` con `cargo-zigbuild`; verificación de ELF
  estático y smoke TLS en x86_64 con `scripts/smoke-tls.sh`.
- `hostmetrics-benches` con Criterion: parsers, colección con colector falso,
  merge por capacidades y serialización JSON del snapshot.
- `fuzz/` con seis targets (`meminfo`, `diskstats`, `battery`, `pairing`,
  `config`, `api_json`), corpus inicial y compilación en CI con nightly.
- `scripts/tls-audit.sh` y `docs/validation/m3.md` con `testssl.sh`,
  resultados de TLS 1.2/1.3, hardening y benchmarks.
- `hostmetrics-daemon` pasa a lib+bin; `hostmetrics-collectors::parsers` y
  `hostmetrics-core::merge` son API pública documentada para benches y fuzz.
- 129 tests (126 previos + 3 de invariantes de packaging).
- ADR-0007 (paquete `.deb`), ADR-0008 (musl), ADR-0009 (hardening) y
  ADR-0010 (verificación M3).
- Gates locales verdes: `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  `cargo test --workspace --all-features`, `cargo deny check`, `cargo audit`,
  `cargo xtask openapi --check`,
  `npx @redocly/cli lint openapi/openapi.json`,
  `cargo bench --workspace --no-run`, `systemd-analyze security`, `testssl.sh`
  y `.deb` reproducible con instalación limpia.
- Cross-build musl y `cargo +nightly fuzz build` quedan como gates de CI por
  el tiempo de descarga de Zig, Rustup y nightly en la sesión local.

**Siguiente paso: M4.** App Android Kotlin/Compose.

**M4 completado (2026-12-09):**

- `android/`: app Kotlin + Jetpack Compose con `MainActivity` única,
  `HostmetricsViewModel` y navegación por estado; `MetricsSource` separa la UI
  del transporte y permite tests en JVM.
- Pairing manual y por QR contra `POST /api/v1/pair`, con `Probar TLS` que
  captura y fija el SHA-256 del certificado antes de vincular.
- `X509TrustManager` propio para pinning; el token se cifra con AES-GCM y una
  clave no exportable de Android Keystore; `allowBackup=false` y sin tráfico en
  claro.
- Pantallas de resumen, recursos (CPU/núcleos, memoria/swap, GPU, discos, red,
  batería, sensores), apps/procesos con búsqueda y orden, detalle de proceso,
  detalle de red, host/conexión y pairing.
- SSE `/api/v1/events` con `SseParser` propio y fallback automático a polling
  cada 2 s; reintento de SSE cada 10 s y cancelación del polling al recuperar
  el stream.
- Rotación de token desde la app: el token nuevo sustituye al anterior en
  Keystore y el cliente pineado se reconstruye sin I/O de red en el hilo
  principal (`dispatcher.executorService.shutdown()`, sin `evictAll()`), lo que
  corrige el `NetworkOnMainThreadException` detectado en dispositivo.
- 22 iconos outline de Tabler 3.56.0 vendorizados como `ImageVector` con los
  SVG fuente en `android/tools/tabler-icons/`; `material-icons-extended`
  eliminado. Licencia MIT en `THIRD_PARTY_NOTICES.md`.
- 19 tests unitarios (DTOs, SSE, fingerprint, QR, formato y ViewModel);
  `assembleDebug` compila y CI ejecuta tests + APK con JDK 17 y SDK 36.
- Validación en dispositivo real (Samsung A54): pairing manual con fingerprint,
  SSE con datos reales, navegación por todas las secciones, búsqueda de
  procesos y rotación de token sin crash ni `StrictMode` violado.
- ADR-0011 (arquitectura del cliente) y ADR-0012 (iconos vendorizados);
  `docs/android.md` con arquitectura, pairing, SSE, diseño, build y límites.

**Siguiente paso: release v0.1.0.** Cerrar Phase B con el binario musl, el
`.deb` y el APK; antes de publicar, decidir firma de release, activar R8 y
evaluar tests instrumentados y foreground service.

**M5 completado (2026-12-09) — v0.1.0:**

- Android `release` con R8, `shrinkResources` y `proguard-rules.pro`; APK de
  release ~1,7 MB frente a ~12 MB de debug. Reglas para
  kotlinx.serialization, OkHttp, Compose y ZXing.
- Firma fuera del repositorio: `build.gradle.kts` lee
  `HOSTMETRICS_KEYSTORE_PROPERTIES` o
  `~/.config/hostmetrics/android-release.properties`; sin archivo el APK sale
  sin firmar y CI sigue pudiendo validar R8.
- `.github/workflows/release.yml`: tag `v*` → binarios musl x86_64/aarch64,
  `.deb` amd64, APK/AAB, `SHA256SUMS` y GitHub Release con notas generadas.
- CI Android compila `assembleRelease` en cada PR para detectar regresiones de
  R8 sin necesitar la clave.
- `docs/release.md` (versionado, artefactos, firma local/CI, verificación,
  reproducibilidad y rollback) y ADR-0013.
- Validación en Samsung A54 con el APK firmado: instalación, arranque, pairing,
  deserialización con R8, SSE y snapshot.

**Siguiente paso: v0.1.x.** Publicar `v0.1.0`, y después decidir M6:
foreground service para Doze, tests instrumentados, actualización in-app y
hardening adicional del agente.

**M6 completado (2026-12-09) — onboarding QR-first (v0.2.0):**

- `hostmetrics pair` imprime el QR por defecto con el contrato de la app
  `{v, url, fingerprint_sha256, code}`; `--no-qr`, `--url` y `--json` cubren
  terminales, VPN y scripts.
- `hostmetrics onboard` en un solo comando: LAN + bind, init de config/DB/TLS,
  propietario `hostmetrics`, `systemctl enable --now`, espera del socket y
  pairing con QR.
- Puesta en marcha en **3 pasos**: `dpkg -i`, `sudo hostmetrics onboard`,
  escanear el QR.
- Render Unicode con `qrcode` 0.15 sin feature `image`; polaridad forzada en
  terminales oscuros.
- Tests del payload, del render y del subcomando; ADR-0014.
- v0.2.0: `Cargo.toml`, crates internos y app Android (`versionCode 2`).

**Siguiente paso: v0.2.x.** Publicar `v0.2.0` con el APK firmado y decidir M7:
foreground service para Doze, tests instrumentados, actualización in-app y
hardening adicional del agente.

## 9. Estructura objetivo (resumen)

```
hostmetrics/
├─ Cargo.toml, rust-toolchain.toml, rustfmt.toml, clippy.toml, deny.toml
├─ .github/workflows/{ci,release}.yml
├─ docs/{architecture,api,security,plugins,operations,android,release}.md
├─ docs/decisions/ADR-0001..0014*.md
├─ docs/validation/m3.md
├─ openapi/openapi.json
├─ crates/
│  ├─ hostmetrics-model/
│  ├─ hostmetrics-plugin-api/
│  ├─ hostmetrics-core/
│  ├─ hostmetrics-collectors/
│  ├─ hostmetrics-auth/
│  ├─ hostmetrics-storage/
│  ├─ hostmetrics-server/
│  ├─ hostmetrics-daemon/
│  └─ hostmetrics-test-support/
├─ examples/plugin-demo/
├─ xtask/
├─ packaging/{systemd,sysusers.d,tmpfiles.d,config,debian}/
├─ scripts/{smoke-tls,tls-audit}.sh
├─ benches/
├─ fuzz/
└─ android/
   ├─ app/                       Kotlin + Compose
   ├─ gradle/                    version catalog y wrapper
   └─ tools/tabler-icons/svg/    fuentes de los iconos
```

Detalle de módulos: `core` (sampler, schedule, merge); `collectors` (host, cpu, memory, meminfo_linux, process, network, disks, diskstats_linux, gpu, components, battery, battery_linux, privacy, util); `auth` (device, pairing, token, scope, store, service, rate_limit, error); `storage` (redb_store, audit, error); `server` (router, state, auth, error, request, handlers, openapi, tls); `daemon` (main, cli, config, paths, app, bootstrap, admin, telemetry).

## 10. Riesgos principales

| Riesgo | Mitigación |
|---|---|
| `sysinfo` 0.40 cambió APIs (`new_all` → `Result`) | Versión pinneada; adaptadores aislados; tests por colector |
| GPU depende de NVML/Vulkan y drivers | `Option`; `/info` marca `unavailable`; probar en hardware real |
| Procesos de otros usuarios restringidos (`CAP_SYS_PTRACE`/`CAP_PERFMON`) | No elevar privilegios; documentar y exponer `permission_denied` |
| Certificado + cambio de IP rompe pinning | Incluir IPs al generar; regeneración explícita; re-pair |
| Android Doze detiene SSE/polling | v1 solo foreground; foreground service/WorkManager después |
| `ring` + musl/ARM | `cargo-zigbuild`/`cross` en CI; fallback documentado; smoke TLS en x86_64 |
| Hardening systemd vs GPU (`MemoryDenyWriteExecute`) | No se activa por defecto; drop-in explícito; CPU/procesos no se ocultan |
| Deriva de OpenAPI | `xtask openapi --check` + lint en CI |
| Deriva de packaging | Job de `.deb` reproducible y test de invariantes de la unidad |
| Sobrediseño | Sin bus de eventos, sin WASM, sin motor de reglas; lista “out” cerrada |

## 11. Referencias y contexto

**Versiones consultadas el 2026-12-08** vía `crates.io` API y docs.rs/Context7/GitHub raw.

| Área | Versión | Enlace |
|---|---|---|
| Rust estable instalado | 1.100.0 | `rustc -Vv`; https://doc.rust-lang.org/ |
| axum | 0.8.9 | https://docs.rs/axum/0.8.9/axum/ · SSE: https://docs.rs/axum/0.8.9/axum/response/sse/index.html |
| axum-server | 0.9.2 | https://docs.rs/axum-server/0.9.2/axum_server/ · RustlsConfig: https://docs.rs/axum-server/0.9.2/axum_server/tls_rustls/struct.RustlsConfig.html |
| tokio | 1.54.1 | https://docs.rs/tokio/1.54.1/tokio/ · watch: https://docs.rs/tokio/1.54.1/tokio/sync/watch/struct.Sender.html |
| tokio-stream | 0.1.19 | https://docs.rs/tokio-stream/0.1.19/tokio_stream/wrappers/struct.WatchStream.html |
| tokio-util | 0.7.20 | https://docs.rs/tokio-util/0.7.20/tokio_util/sync/struct.CancellationToken.html |
| sysinfo | 0.40.5 | https://docs.rs/sysinfo/0.40.5/sysinfo/ · System: https://docs.rs/sysinfo/0.40.5/sysinfo/struct.System.html · GPU: https://docs.rs/sysinfo/0.40.5/sysinfo/struct.Gpus.html · Process: https://docs.rs/sysinfo/0.40.5/sysinfo/struct.Process.html · Disks: https://docs.rs/sysinfo/0.40.5/sysinfo/struct.Disk.html · Network: https://docs.rs/sysinfo/0.40.5/sysinfo/struct.NetworkData.html · Components: https://docs.rs/sysinfo/0.40.5/sysinfo/struct.Component.html · Migración: https://github.com/GuillaumeGomez/sysinfo/blob/v0.40.5/migration_guide.md |
| utoipa / utoipa-axum | 6.0.0 / 0.3.0 | https://docs.rs/utoipa/6.0.0/utoipa/ · https://docs.rs/utoipa-axum/0.3.0/utoipa_axum/router/struct.OpenApiRouter.html |
| rustls | 0.23.48 | https://docs.rs/rustls/0.23.48/rustls/ |
| rcgen | 0.14.12 | https://docs.rs/rcgen/0.14.12/rcgen/ |
| redb | 5.0.1 | https://docs.rs/redb/5.0.1/redb/ |
| governor | 0.10.4 | https://docs.rs/governor/0.10.4/governor/struct.RateLimiter.html |
| getrandom | 0.4.4 | https://docs.rs/getrandom/0.4.4/getrandom/fn.fill.html |
| tower-http | 0.7.1 | https://docs.rs/tower-http/0.7.1/tower_http/ |
| toml | 1.2.3 | https://docs.rs/toml/1.2.3/toml/ |
| time / uuid / serde | 0.3.55 / 1.29.3 / 1.0.230 | https://docs.rs/time/0.3.55/time/ · https://docs.rs/uuid/1.29.3/uuid/ · https://docs.rs/serde/1.0.230/serde/ |
| RFC 9457 (Problem Details) | — | https://www.rfc-editor.org/rfc/rfc9457.html |
| OWASP API Security Top 10 2023 | — | https://owasp.org/API-Security/editions/2023/en/0x11-t10/ |
| Rust API Guidelines | — | https://rust-lang.github.io/api-guidelines/checklist.html |
| Linux `/proc` | 7.4.0-rc6 | https://docs.kernel.org/filesystems/proc.html |
| systemd hardening | latest | https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html · https://www.freedesktop.org/software/systemd/man/latest/systemd-analyze.html |
| OpenAPI 3.1 | — | https://spec.openapis.org/oas/v3.1.0.html |
| SemVer | — | https://semver.org/ |
| Resources (solo UX, GPL-3.0) | — | https://apps.gnome.org/Resources/ · https://gitlab.gnome.org/GNOME/Incubator/resources |
| Android Compose / Keystore / Network Security | — | https://developer.android.com/develop/ui/compose · https://developer.android.com/privacy-and-security/keystore · https://developer.android.com/privacy-and-security/security-config |
| GitHub Actions | — | https://docs.github.com/en/actions |
| cargo-deny / RustSec / testssl.sh | — | https://embarkstudios.github.io/cargo-deny/ · https://rustsec.org/ · https://testssl.sh/ |
| Schemathesis / Redocly | — | https://schemathesis.readthedocs.io/ · https://redocly.com/docs/cli/ |
| cargo-zigbuild / cargo-deb | — | https://github.com/rust-cross/cargo-zigbuild · https://github.com/kornelski/cargo-deb |

**Datos reales del host usados como referencia:** `/proc/stat`, `/proc/meminfo`, `/proc/net/dev`; existe `/sys/class/power_supply/BAT0`; no hay `nvidia-smi`, `rocm-smi` ni `intel_gpu_top`, así que GPU no se pudo validar en este host.

## 12. Handoff para la próxima sesión

1. Leer este `ROADMAP.md` y respetar las decisiones congeladas.
2. M0–M5 están completados; la v0.1.0 se publica empujando el tag `v0.1.0`
   (ver `docs/release.md`).
3. La firma Android vive fuera del repo; en CI se configura con los secretos
   `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`
   y `ANDROID_KEY_PASSWORD`.
4. Próximo milestone (M6) a decidir: foreground service para Doze, tests
   instrumentados, actualización in-app y hardening adicional del agente.
5. Conserva el contrato `/api/v1` y el vertical slice: `/health`, `/ready`,
   `/info`, `/snapshot`, `/processes`, `/events`, pairing, rotación y apagado
   ordenado.
6. No copiar código de Resources. Solo UX y nombres de métricas.
7. No hacer commit ni push sin pedido explícito.

**Prompt sugerido para la nueva sesión:**

```text
Continúa Hostmetrics en /home/luisma/dev/active/hostmetrics.
Lee ROADMAP.md. M0–M5 están completados y la v0.1.0 está lista para publicar.
Propón y ejecuta M6 respetando las decisiones congeladas.
```
