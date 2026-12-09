# Changelog

Todos los cambios relevantes se documentan aquí. El formato sigue
[Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa
[Semantic Versioning](https://semver.org/).

## [Unreleased]

_Nada todavía._

## [0.2.0] - 2026-12-09

### Added

#### M6 — onboarding QR-first (2026-12-09)

- `hostmetrics pair` renderiza el QR de pairing por defecto con el payload
  `{v, url, fingerprint_sha256, code}`; `--no-qr` y `--json` siguen
  disponibles y el texto mantiene código, URL y fingerprint.
- `hostmetrics onboard`: activa LAN, inicializa estado y certificado, ajusta
  propietario y permisos, arranca `hostmetrics.service`, espera el socket y
  crea el par con QR. `--url`, `--no-start`, `--no-qr` y `--json` como
  escotillas.
- Puesta en marcha en tres pasos: `.deb`, `sudo hostmetrics onboard`, escanear.
- QR forzado a negro sobre blanco en terminales para temas oscuros.
- Dependencia `qrcode` 0.15 sin la feature `image`; solo render Unicode.
- Tests del payload del QR, del render y del parsing del subcomando `onboard`.
- `onboard` reinicia el servicio tras reescribir la configuración para que un
  cambio de bind/LAN se aplique aunque ya estuviera corriendo.
- ADR-0014.

#### M5 — release v0.1.0 (2026-12-09)

- Build `release` de Android con R8, `shrinkResources` y reglas ProGuard para
  kotlinx.serialization, OkHttp y ZXing; APK de release de ~1,7 MB frente a
  ~12 MB de debug.
- Firma Android fuera del repositorio: `build.gradle.kts` lee
  `HOSTMETRICS_KEYSTORE_PROPERTIES` o
  `~/.config/hostmetrics/android-release.properties`; sin archivo, el build
  sale sin firmar.
- `.github/workflows/release.yml`: tag `v*` → binarios musl x86_64/aarch64,
  `.deb` amd64, APK/AAB Android, `SHA256SUMS` y GitHub Release.
- `.deb` reproducible también con `SOURCE_DATE_EPOCH` en el futuro: los
  `md5sums` se generan antes de normalizar los timestamps del árbol.
- CI compila `assembleRelease` en cada PR para detectar regresiones de R8.
- `docs/release.md` con versionado, artefactos, firma local/CI, verificación,
  reproducibilidad y rollback; ADR-0013.
- Validación del APK firmado en Samsung A54: arranque, pairing, deserialización
  con R8 activo, SSE y snapshot.

#### M4 — app Android Kotlin/Compose (2026-12-09)

- `android/`: app Compose con `MainActivity` única, `HostmetricsViewModel`,
  navegación por estado y `MetricsSource` como puerto testeable.
- Pairing manual y por QR contra `POST /api/v1/pair`; `Probar TLS` captura y
  fija el SHA-256 del certificado antes de vincular.
- Pinning con `X509TrustManager` propio, token AES-GCM con clave no exportable
  de Android Keystore, `allowBackup=false` y `cleartextTrafficPermitted=false`.
- Pantallas de resumen, recursos (CPU/núcleos, memoria/swap, GPU, discos, red,
  batería, sensores), apps/procesos, detalle de proceso, detalle de red,
  host/conexión y pairing.
- SSE `/api/v1/events` con `SseParser` propio y fallback a polling cada 2 s;
  reintento de SSE cada 10 s y cancelación del polling al recuperar el stream.
- Rotación de token desde la app con reconstrucción del cliente pineado sin
  I/O de red en el hilo principal.
- 22 iconos outline de Tabler 3.56.0 vendorizados como `ImageVector`, SVG
  fuente en `android/tools/tabler-icons/` y aviso MIT en
  `THIRD_PARTY_NOTICES.md`; se elimina `material-icons-extended`.
- 19 tests unitarios (DTOs, SSE, fingerprint, QR, formato y ViewModel).
- CI Android con JDK 17, SDK 36, `testDebugUnitTest` y `assembleDebug`.
- ADR-0011 (arquitectura del cliente) y ADR-0012 (iconos vendorizados);
  `docs/android.md` con arquitectura, pairing, SSE, diseño, build y límites.

#### M3 — packaging, hardening y verificación (2026-12-09)

- `packaging/debian/`: script `build-deb.sh` reproducible sobre `dpkg-deb`,
  `control.in`, `copyright`, `conffiles`, `postinst`, `prerm` y `postrm`.
  Empaqueta el binario musl estático, unidad systemd, `sysusers.d`,
  `tmpfiles.d`, configuración de ejemplo y documentación.
- `packaging/systemd/hostmetrics.service`: hardening ampliado con
  `ProtectKernel*`, `ProtectClock`, `ProtectControlGroups`,
  `SystemCallFilter=@system-service` y excepciones documentadas para GPU y
  procesos.
- `packaging/config/hostmetrics.toml`, `packaging/tmpfiles.d/` y notas de
  instalación, upgrade y backup/restore en `docs/operations.md`.
- Builds musl `x86_64` y `aarch64` con `cargo-zigbuild`; script
  `scripts/smoke-tls.sh` para verificar TLS en el binario estático.
- `hostmetrics-benches`: Criterion para parsers y para colección, merge y
  serialización del snapshot.
- `fuzz/`: targets para `meminfo`, `diskstats`, `uevent`, pairing/HMAC,
  configuración TOML y JSON de la API, con corpus inicial.
- `scripts/tls-audit.sh` y `docs/validation/m3.md` con la auditoría
  `testssl.sh`, el resultado de `systemd-analyze security` y los benchmarks.
- `hostmetrics-daemon` pasa a lib+bin para que tests y fuzz puedan cargar
  `Config` sin arrancar el proceso.
- `hostmetrics-collectors::parsers` y `hostmetrics-core::merge` quedan como
  API pública documentada para benches y fuzz.
- CI: jobs de packaging reproducible, cross-build musl, benches compile, fuzz
  build y `systemd-analyze security`.
- ADR-0007 (paquete `.deb`), ADR-0008 (musl), ADR-0009 (hardening) y
  ADR-0010 (verificación M3).
- Tests de invariantes de packaging (unidad, configuración y metadatos
  Debian).

#### M2 — colectores Linux, SSE y OpenAPI (2026-12-09)

- `hostmetrics-model`: campo `apps: Vec<AppGroup>` aditivo en `Snapshot`
  (schema 1), validación de grupos y `ToSchema` opcional tras la feature
  `schema`.
- `hostmetrics-plugin-api` / `hostmetrics-core`: `set_apps`, `push_app` y
  fusión por `Capability::App`; `CollectorHealth::as_str`.
- `hostmetrics-collectors`: red (sysinfo, tasas por segundo, IPs, MACs y link
  speed), discos (uso de sysinfo + `/proc/diskstats` sin doble conteo de
  particiones), GPU, componentes y batería (`/sys/class/power_supply`).
  Agrupación de apps en el colector de procesos; política `Privacy`
  configurable.
- `hostmetrics-auth`: `AuthService::rotate_token` y puerto
  `revoke_tokens_for_device`.
- `hostmetrics-storage`: revocación masiva de tokens por dispositivo en redb.
- `hostmetrics-server`: `/ready`, `/openapi.json`, endpoints por sección,
  `/apps`, `/processes/{pid}`, SSE `/events` con `watch` + `tokio-stream`,
  `POST /devices/rotate`, DTOs y OpenAPI 3.1 con `utoipa`/`utoipa-axum`.
- `hostmetrics-daemon`: configuración de todos los colectores, sección
  `[privacy]`, validación de cadencias y de `apps` dependiente de procesos.
- OpenAPI determinista en `openapi/openapi.json`, `cargo xtask openapi` y
  `--check`; CI verifica la deriva.
- ADR-0004 (apps en el snapshot), ADR-0005 (OpenAPI desde el código) y
  ADR-0006 (defaults de privacidad).
- Tests nuevos de parsers con fixtures reales, colectores, SSE, rotación,
  redacción, endpoints por sección y OpenAPI determinista.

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
- M3: unidad systemd con exposición 1.9 (`systemd-analyze security`), sin
  capacidades y con filtro de syscalls; el conffile es `root:hostmetrics 0640`
  y el `.deb` no arranca el servicio automáticamente.
- M3: TLS 1.2/1.3 con `ring`; auditoría `testssl.sh` sin TLS 1.0/1.1 ni
  cifrados no-AEAD.
- M4: la app solo acepta el certificado cuyo SHA-256 está fijado, guarda el
  token cifrado en Keystore y no escribe credenciales en logs ni en la UI.

### Gates

- M6 local verde (2026-12-09): `cargo test --workspace --all-features` (tests
  de payload QR, render y subcomando `onboard`), QR renderizado en terminal y
  en pipe, `onboard --no-start` y fallback sin systemd/root, `assembleRelease`
  0.2.0 con R8.
- M5 local verde (2026-12-09): `./gradlew assembleRelease` firmado
  (`apksigner verify`), instalación del APK de release, pairing, SSE y
  snapshot con R8 activo; `cargo fmt` y `cargo test --workspace` en verde.
- M5 CI: workflow `Release` en tags `v*` y `assembleRelease` en el job Android.
- M4 local verde (2026-12-09): `./gradlew testDebugUnitTest` (19 tests),
  `./gradlew assembleDebug`, instalación en Samsung A54 con pairing real,
  SSE/polling, navegación por todas las secciones y rotación de token sin
  crash ni `NetworkOnMainThreadException`.
- M4 CI (2026-12-09): job `android` con JDK 17, SDK 36,
  `testDebugUnitTest`, `assembleDebug` y APK como artefacto.
- M3 local verde (2026-12-09): `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  `cargo test --workspace --all-features` (129 tests), `cargo deny check`,
  `cargo audit`, `cargo xtask openapi --check`,
  `npx @redocly/cli lint openapi/openapi.json`,
  `cargo bench --workspace --no-run`, `systemd-analyze security` (1.9),
  `testssl.sh` y `.deb` reproducible con instalación limpia.
- M3 CI (2026-12-09): jobs para cross-build musl x86_64/aarch64, packaging
  con binario musl y `cargo +nightly fuzz build`.
- M2 verde (2026-12-09): `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  `cargo test --workspace --all-features`, `cargo deny check`, `cargo audit`,
  `cargo xtask openapi --check` y `npx @redocly/cli lint openapi/openapi.json`.
- M1 verde (2026-12-09): `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  `cargo test --workspace --all-features`, `cargo deny check`, `cargo audit`.
