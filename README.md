# Hostmetrics

Agente headless en Rust que expone métricas de un host Linux a una app Android
Kotlin/Compose mediante HTTPS con pairing y tokens.

**Estado:** v0.2.0 (2026-12-09). Phase B cerrada: agente Linux con todos los
colectores, SSE, OpenAPI 3.1, pairing QR por defecto, rotación de token, `.deb`
reproducible, builds musl, hardening systemd, benches, fuzz y app Android
Kotlin/Compose contra el contrato v1.

## Puesta en marcha (3 pasos)

```bash
sudo dpkg -i hostmetrics_0.2.0-1_amd64.deb
sudo hostmetrics onboard        # LAN + servicio + QR de pairing
```

Escanea el QR con la app y listo. Si el móvil llega por otra interfaz (VPN,
Tailscale), usa `sudo hostmetrics onboard --url https://<ip>:7878`. Para ver
el código sin QR: `hostmetrics pair --no-qr`.

## Release v0.2.0

Un tag `v*` publica binarios musl x86_64/aarch64, `.deb` amd64, APK/AAB de
Android, `SHA256SUMS` y notas generadas en GitHub Releases.

```bash
git tag -a v0.2.0 -m "Hostmetrics 0.2.0"
git push origin v0.2.0
```

La firma Android vive fuera del repositorio y se configura en CI con secretos;
el proceso completo está en [docs/release.md](docs/release.md).

## Qué incluye M4

- App Android Kotlin + Jetpack Compose en `android/`: pairing manual y por QR,
  pinning del fingerprint, token cifrado en Android Keystore y navegación por
  estado.
- Pantallas de resumen, recursos, apps/procesos con búsqueda y detalle,
  detalle de red, sensores y host/conexión.
- SSE `/api/v1/events` con fallback automático a polling cada 2 s y rotación
  de token desde la app.
- 22 iconos Tabler vendorizados como `ImageVector`; sin
  `material-icons-extended`.
- 19 tests unitarios y CI Android con JDK 17 y SDK 36.

## Qué incluye M3

- Paquete `.deb` reproducible con binario estático musl, unidad systemd
  endurecida, usuario de sistema, configuración de ejemplo y soporte de
  upgrade.
- Cross-build musl para `x86_64` y `aarch64` con `cargo-zigbuild` en CI;
  verificación de que `ring`/Rustls enlazan y de que el binario x86_64 arranca
  con TLS.
- Unidad systemd con `systemd-analyze security` en 1.9 (OK) y decisiones
  documentadas para no romper GPU ni el barrido de procesos.
- Benchmarks Criterion para parsers y para el trabajo por tick del sampler
  (colección, merge y serialización JSON).
- Fuzz targets para `/proc/meminfo`, `/proc/diskstats`, `uevent` de batería,
  pairing/HMAC, configuración TOML y JSON de la API, con corpus inicial.
- Auditoría TLS con `testssl.sh` contra el certificado autofirmado local.
- Guía de operación ampliada: instalación, upgrade, backup/restore, hardening,
  diagnóstico, límites y seguridad.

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
- Unidad systemd base en `packaging/systemd/`.

## Inicio rápido

### Paquete `.deb`

```bash
cargo build --release -p hostmetrics-daemon
packaging/debian/build-deb.sh --binary target/release/hostmetrics \
  --target x86_64-unknown-linux-gnu
sudo dpkg -i target/deb/hostmetrics_0.2.0-1_amd64.deb
sudo hostmetrics onboard
```

`onboard` activa LAN, crea estado y certificado, arranca el servicio y muestra
el QR de pairing. El paquete crea el usuario `hostmetrics`; no habilita el
servicio por sí solo. Para un binario portable, usa el target
`x86_64-unknown-linux-musl`.

### Desde el código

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

### App Android

```bash
cd android
./gradlew testDebugUnitTest
./gradlew assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

La app pide la URL del agente (`https://<ip-lan>:7879`), el fingerprint que
imprime `hostmetrics init`/`pair` y el código temporal. Requisitos: JDK 17,
Android SDK 36 y Gradle wrapper 8.13.

## Documentación

- Plan y decisiones: [ROADMAP.md](ROADMAP.md)
- Contrato HTTP: [docs/api.md](docs/api.md)
- Operación, instalación y systemd: [docs/operations.md](docs/operations.md)
- App Android: [docs/android.md](docs/android.md)
- Release y firma: [docs/release.md](docs/release.md)
- Validación de M3: [docs/validation/m3.md](docs/validation/m3.md)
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
cargo bench --workspace --no-run
systemd-analyze security --offline=yes --threshold=3 \
  packaging/systemd/hostmetrics.service
```

Los targets de fuzz se compilan aparte:

```bash
cargo install cargo-fuzz --locked
cargo +nightly fuzz build
```

La app Android se valida con:

```bash
cd android
./gradlew testDebugUnitTest
./gradlew assembleDebug
./gradlew assembleRelease   # R8; firmado si hay keystore
```

## Licencia

MIT OR Apache-2.0. No contiene código de GNOME Resources; solo se usa como
referencia de UX.
