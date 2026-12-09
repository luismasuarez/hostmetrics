# Operación

## Archivos y permisos

| Ruta | Contenido | Modo |
|---|---|---|
| `~/.config/hostmetrics/config.toml` o `--config` | Configuración TOML. | `0600` usuario / `0640 root:hostmetrics` paquete |
| `<data_dir>/hostmetrics.redb` | Dispositivos, tokens y pairing. | `0600` |
| `<data_dir>/audit.jsonl` | Auditoría JSONL. | `0600` |
| `<data_dir>/tls/cert.pem` | Certificado autofirmado. | `0600` |
| `<data_dir>/tls/key.pem` | Clave privada. | `0600` |
| `<data_dir>/control.sock` | Administración local. | `0600` |

El directorio de datos y `tls/` se crean con `0700`. El `data_dir` por defecto
es `$XDG_DATA_HOME/hostmetrics` o `~/.local/share/hostmetrics`. Usa siempre una
ruta absoluta en `storage.data_dir`; el daemon rechaza rutas relativas.

En una instalación de sistema, `/etc/hostmetrics/config.toml` queda como
`root:hostmetrics` con modo `0640`: el servicio lo lee, pero no lo modifica.
Los datos, el certificado, la clave y el socket siguen siendo `0600` y
propiedad de `hostmetrics`.

## Configuración

El TOML usa `deny_unknown_fields`: una clave desconocida impide arrancar. Las
secciones de colectores aceptan `enabled` e `interval_secs`:

```toml
[collectors.cpu]
enabled = true
interval_secs = 1

[collectors.apps]
enabled = true

[privacy]
redact_cmdline = true
redact_users = true
redact_ips = false
redact_macs = true
```

- Cadencias por defecto: CPU/memoria/red 1 s; GPU/procesos 2 s;
  discos/componentes 5 s; batería 10 s.
- `collectors.apps` exige `collectors.processes.enabled = true`; reutiliza su
  barrido para no duplicar la tabla de procesos.
- Los valores de `interval_secs` deben estar entre 1 y 86400.
- `[privacy]` se aplica en los colectores: `cmdline` y usuarios quedan en
  `null` por defecto; las IPs se muestran para diagnóstico y las MACs se
  ocultan. Cambiarlo requiere reiniciar el daemon.
- Los totales y tasas de E/S de disco se calculan por dispositivo de bloque
  completo (`/proc/diskstats`), no por partición; un mismo dispositivo montado
  en varias rutas muestra el mismo contador sin sumar dos veces los sectores.

## Instalación como usuario

```bash
hostmetrics init
hostmetrics run
```

`init` crea configuración, base de datos, audit log y certificado, e imprime
el fingerprint. `run` bloquea la terminal y registra JSON por stderr.

## Instalación desde `.deb`

El paquete se construye con `packaging/debian/build-deb.sh` y contiene:

| Ruta | Contenido |
|---|---|
| `/usr/bin/hostmetrics` | Binario estático musl. |
| `/usr/lib/systemd/system/hostmetrics.service` | Unidad endurecida. |
| `/usr/lib/sysusers.d/hostmetrics.conf` | Usuario y grupo `hostmetrics`. |
| `/usr/lib/tmpfiles.d/hostmetrics.conf` | `/var/lib/hostmetrics` con `0700`. |
| `/etc/hostmetrics/config.toml` | Conffile con `data_dir` de sistema. |
| `/usr/share/doc/hostmetrics/` | README, changelog, licencias y copyright. |

```bash
# Construir el binario portable y el paquete.
cargo zigbuild --release --locked -p hostmetrics-daemon \
  --target x86_64-unknown-linux-musl
packaging/debian/build-deb.sh --target x86_64-unknown-linux-musl

# Instalar en un host limpio.
sudo dpkg -i target/deb/hostmetrics_0.2.0-1_amd64.deb
sudo hostmetrics onboard
```

`onboard` activa LAN, inicializa estado y certificado, ajusta el propietario al
usuario de servicio, arranca `hostmetrics.service` y muestra el QR de pairing.
Es la superficie recomendada de tres pasos: instalar, `onboard`, escanear.
Se puede volver a ejecutar para cambiar el bind o el puerto: reescribe la
configuración y reinicia el servicio.

El `postinst` ejecuta `systemd-sysusers` y `systemd-tmpfiles`, crea la base de
datos y el certificado con `hostmetrics init` si aún no existen, y ajusta los
propietarios. No sobrescribe el conffile ni habilita el servicio. En un
contenedor sin systemd, el `postinst` omite esos pasos y solo deja el binario
y el directorio de estado.

### Reproducibilidad

`build-deb.sh` normaliza propietario, grupo, modos y fechas con
`SOURCE_DATE_EPOCH` (por defecto, la fecha del último commit) y usa
`dpkg-deb --root-owner-group`. Dos ejecuciones con el mismo binario y el mismo
`SOURCE_DATE_EPOCH` producen el mismo SHA-256:

```bash
packaging/debian/build-deb.sh --target x86_64-unknown-linux-musl \
  --output-dir target/deb-a
packaging/debian/build-deb.sh --target x86_64-unknown-linux-musl \
  --output-dir target/deb-b
sha256sum target/deb-a/*.deb target/deb-b/*.deb
```

### Upgrade y downgrade

```bash
sudo dpkg -i hostmetrics_0.2.0-1_amd64.deb
```

- La configuración es un conffile: `dpkg` conserva los cambios locales y pide
  confirmación si el paquete trae una versión nueva.
- La base de datos redb y el audit log se conservan. `postinst` solo
  inicializa si falta `hostmetrics.redb`.
- El certificado y la clave TLS se conservan; no hace falta volver a hacer
  pairing tras un upgrade normal.
- Para volver a una versión anterior, instala el `.deb` antiguo con `dpkg -i`.
  Si la versión nueva cambió el esquema de datos, restaura una copia previa
  (ver “Copia de seguridad”).
- Para desinstalar sin borrar datos: `sudo dpkg -r hostmetrics`. El directorio
  `/var/lib/hostmetrics` se mantiene. Bórralo manualmente si quieres eliminar
  tokens, auditoría y certificado.

## Binarios musl

Los builds estáticos no dependen de la glibc del host:

```bash
rustup target add x86_64-unknown-linux-musl aarch64-unknown-linux-musl
cargo install cargo-zigbuild --locked
# Requiere zig en PATH; en CI se instala con setup-zig.
cargo zigbuild --release --locked -p hostmetrics-daemon \
  --target x86_64-unknown-linux-musl
cargo zigbuild --release --locked -p hostmetrics-daemon \
  --target aarch64-unknown-linux-musl
file target/x86_64-unknown-linux-musl/release/hostmetrics
file target/aarch64-unknown-linux-musl/release/hostmetrics
```

`ring` y Rustls se compilan para ambos targets. En CI, el binario x86_64 se
prueba con `scripts/smoke-tls.sh`; el de aarch64 se valida por compilación y
tipo de ELF (no hay hardware ARM en el runner). Si `cargo-zigbuild` no está
disponible, el fallback es el build GNU del `.deb` o `cross` con la imagen
oficial; el contrato de la API no cambia.

## Instalación con systemd (manual)

La unidad vive en `packaging/systemd/hostmetrics.service` y el usuario en
`packaging/sysusers.d/hostmetrics.conf`. Para una instalación manual:

```bash
sudo install -m 0644 packaging/sysusers.d/hostmetrics.conf /etc/sysusers.d/hostmetrics.conf
sudo systemd-sysusers
sudo install -m 0644 packaging/systemd/hostmetrics.service /etc/systemd/system/hostmetrics.service
sudo install -d -o hostmetrics -g hostmetrics -m 0700 /var/lib/hostmetrics
sudo install -d -m 0755 /etc/hostmetrics
sudo install -m 0640 -o root -g hostmetrics packaging/config/hostmetrics.toml /etc/hostmetrics/config.toml
sudo hostmetrics --config /etc/hostmetrics/config.toml init \
  --data-dir /var/lib/hostmetrics --force
sudo chown -R hostmetrics:hostmetrics /var/lib/hostmetrics
sudo chown root:hostmetrics /etc/hostmetrics/config.toml
sudo chmod 0640 /etc/hostmetrics/config.toml
sudo systemctl daemon-reload
sudo systemctl enable --now hostmetrics
```

`init` se ejecuta como root para poder crear la base de datos, el certificado y
la clave; después se ajustan los propietarios. El servicio corre siempre como
`hostmetrics`.

El servicio usa `StateDirectory=hostmetrics` y `ConfigurationDirectory=hostmetrics`.
La configuración debe apuntar `storage.data_dir` a `/var/lib/hostmetrics`.

## Hardening systemd

La unidad aplica, entre otros:

- `NoNewPrivileges`, `CapabilityBoundingSet=` y `UMask=0077`.
- `ProtectSystem=strict`, `ProtectHome`, `ProtectClock`,
  `ProtectControlGroups`, `ProtectHostname`, `ProtectKernelLogs`,
  `ProtectKernelModules` y `ProtectKernelTunables`.
- `RestrictAddressFamilies=AF_INET AF_INET6 AF_UNIX`, `RestrictNamespaces`,
  `RestrictRealtime`, `RestrictSUIDSGID` y `LockPersonality`.
- `SystemCallFilter=@system-service` con `SystemCallErrorNumber=EPERM`.

Validación reproducible, sin arrancar systemd:

```bash
systemd-analyze security --offline=yes packaging/systemd/hostmetrics.service
```

Resultado de M3: exposición **1.9 (OK)**. El detalle está en
[docs/validation/m3.md](validation/m3.md).

### GPU y procesos

La unidad **no** activa `PrivateDevices`, `DevicePolicy=closed`,
`ProtectProc=invisible` ni `ProcSubset=pid`:

- `PrivateDevices`/`DevicePolicy` ocultarían `/dev/dri` y los nodos NVIDIA que
  el colector de GPU necesita.
- `ProtectProc`/`ProcSubset` ocultarían el resto de procesos y `/proc/stat`, y
  dejarían sin datos los colectores de CPU y procesos.

Sin GPU el agente arranca igual: `/gpus` devuelve `[]` y la capacidad se marca
como no disponible en `/info`. Si un driver propietario necesitara memoria
ejecutable, crea un drop-in explícito:

```ini
# /etc/systemd/system/hostmetrics.service.d/gpu.conf
[Service]
MemoryDenyWriteExecute=false
```

La unidad base no activa `MemoryDenyWriteExecute` para evitar ese conflicto por
defecto. No se publica un drop-in con `PrivateDevices=false` porque ya es el
valor efectivo.

## Pairing y dispositivos

Mientras el daemon corre, la CLI habla con él por el socket local. No abre la
base de datos directamente.

```bash
sudo -u hostmetrics hostmetrics --config /etc/hostmetrics/config.toml pair
sudo -u hostmetrics hostmetrics --config /etc/hostmetrics/config.toml devices
sudo -u hostmetrics hostmetrics --config /etc/hostmetrics/config.toml devices --revoke <uuid>
```

`pair` muestra el código y un QR con `{v, url, fingerprint_sha256, code}` que
la app escanea. Opciones útiles:

- `--url https://<ip>:7878` para fijar la URL del QR (VPN, Tailscale, hostname).
- `--no-qr` para mostrar solo el código.
- `--json` para automatización.

El código dura 5 minutos y admite 5 intentos. El token se muestra una sola vez
en la respuesta HTTP de `POST /api/v1/pair`; el cliente debe guardarlo en el
Keystore de Android.

## LAN y VPN

Por defecto el agente escucha en `127.0.0.1`. Para acceder desde otro
dispositivo:

```bash
hostmetrics init --lan --force
```

Esto pone `bind = "0.0.0.0"`, activa `lan = true` e incluye las IPs locales en
los SANs del certificado. Expón el puerto solo en la LAN o en una VPN
(Tailscale, WireGuard); no lo publiques directamente a internet.

Si el certificado ya existe, `--force` no lo regenera. Para regenerarlo:

```bash
systemctl stop hostmetrics
rm -rf /var/lib/hostmetrics/tls
systemctl start hostmetrics
# Hay que hacer pairing otra vez: cambia el fingerprint.
```

## Certificado y pinning

El fingerprint SHA-256 se imprime en `init`, en `pair` y en los logs de
arranque. La app Android debe fijar ese fingerprint. El certificado es ECDSA
P-256, válido por diez años, con SANs de hostname, `localhost`, loopback y las
IPs locales detectadas al generarlo.

## Logs y auditoría

- Logs operativos: JSON en stderr. Con systemd, `journalctl -u hostmetrics -o cat`.
- Auditoría: `<data_dir>/audit.jsonl`, una línea JSON por evento.
- Eventos: `server_started`, `pairing_created`, `pairing_succeeded`,
  `pairing_failed`, `pairing_rate_limited`, `auth_failed`, `device_revoked`,
  `token_rotated`, `token_rotation_failed`, `server_stopped`.

La auditoría nunca incluye tokens, códigos de pairing ni líneas de comandos.

## Benchmarks y fuzz

Los benchmarks no necesitan hardware especial:

```bash
cargo bench --workspace --no-run
cargo bench -p hostmetrics-benches
```

Cubren parsers (`meminfo`, `diskstats`, `uevent`, nombres de dispositivo) y el
trabajo por tick del sampler (colección con un colector falso, merge y
serialización JSON del snapshot).

Los targets de fuzz viven en `fuzz/` y requieren nightly:

```bash
cargo install cargo-fuzz --locked
cargo +nightly fuzz build
cargo +nightly fuzz run meminfo fuzz/corpus/meminfo -- -max_total_time=60
cargo +nightly fuzz run diskstats fuzz/corpus/diskstats -- -max_total_time=60
cargo +nightly fuzz run battery fuzz/corpus/battery -- -max_total_time=60
cargo +nightly fuzz run pairing fuzz/corpus/pairing -- -max_total_time=60
cargo +nightly fuzz run config fuzz/corpus/config -- -max_total_time=60
cargo +nightly fuzz run api_json fuzz/corpus/api_json -- -max_total_time=60
```

CI solo compila los targets; las campañas largas son manuales. Los artefactos
de fallos se guardan en `fuzz/artifacts/` y no se versionan.

## OpenAPI

`openapi/openapi.json` se genera desde el código:

```bash
cargo xtask openapi          # escribe el documento
cargo xtask openapi --check  # falla si el archivo está desactualizado
```

El mismo documento se sirve en `GET /openapi.json`. La tarea no abre la base
de datos ni arranca el daemon. CI ejecuta `--check` para detectar derivas.

## Salud y readiness

- `GET /health`: liveness; no toca sampler ni base de datos.
- `GET /ready`: `200` si hay un snapshot con antigüedad menor que
  `max(3 × cadencia máxima, 10 s)`; `503` con problem details en caso
  contrario.
- `GET /api/v1/events`: SSE autenticado; primer evento con el snapshot actual,
  luego uno por snapshot. Keep-alive cada 15 s.

## Apagado

`SIGINT` y `SIGTERM` inician un apagado ordenado: se deja de aceptar tráfico,
se drenan las peticiones en curso hasta 10 segundos, se detiene el sampler,
se cierra el socket local y se escribe `server_stopped`.

## Copia de seguridad y restauración

Con el daemon detenido, copia el estado completo:

```bash
sudo systemctl stop hostmetrics
sudo tar --numeric-owner -C /var/lib -czf hostmetrics-state.tar.gz hostmetrics
sudo tar -C /etc -czf hostmetrics-config.tar.gz hostmetrics
sudo systemctl start hostmetrics
```

- `hostmetrics.redb` contiene dispositivos, tokens y pairing. Sin ella, todos
  los clientes deben volver a hacer pairing.
- `audit.jsonl` es append-only para el agente; se puede copiar en caliente,
  pero la copia puede perder la última línea.
- `tls/` incluye la clave privada. No la copies a ubicaciones sin cifrar.
- La configuración no contiene secretos, pero identifica el host y el bind.

Restauración:

```bash
sudo systemctl stop hostmetrics
sudo tar -C /var/lib -xzf hostmetrics-state.tar.gz
sudo chown -R hostmetrics:hostmetrics /var/lib/hostmetrics
sudo chmod -R go-rwx /var/lib/hostmetrics
sudo systemctl start hostmetrics
```

Restaurar una base de datos antigua reactiva los tokens que existían en esa
copia e invalida los emitidos después. Si el certificado cambió, la app debe
volver a fijar el fingerprint y hacer pairing.

## Auditoría TLS

El certificado es autofirmado y la app hace pinning; no se valida contra una CA
pública. `testssl.sh` sirve para comprobar protocolos y cifrados, no HSTS ni
transparencia de certificados:

```bash
# testssl.sh se descarga aparte, por ejemplo:
git clone --depth 1 https://github.com/testssl/testssl.sh /tmp/opencode/testssl.sh

TESTSSL=/tmp/opencode/testssl.sh/testssl.sh \
  scripts/tls-audit.sh target/debug/hostmetrics 7898
```

Resultado de M3:

- TLS 1.2 y TLS 1.3 ofrecidos; TLS 1.0 y TLS 1.1 rechazados.
- Solo cifrados AEAD con forward secrecy (AES-GCM y ChaCha20-Poly1305).
- Sin compresión, sin renegociación insegura y sin Heartbleed/CCS.
- HSTS no aplica: la API no se sirve a navegadores y no hay cabecera HSTS.
- El certificado es ECDSA P-256, autofirmado y válido por diez años.

El informe y la fecha de ejecución están en
[docs/validation/m3.md](validation/m3.md).

## Diagnóstico

| Síntoma | Comprobación |
|---|---|
| `hostmetrics pair` falla con "daemon is not running" | `systemctl status hostmetrics`; comprueba la ruta del socket. |
| `curl` rechaza el certificado | Usa `-k` o fija el fingerprint; el certificado es autofirmado. |
| 401 tras cambiar de red | La IP nueva no está en los SANs; regenera el certificado y vuelve a hacer pairing. |
| Un colector aparece `degraded` | `GET /api/v1/info` muestra `last_error`; el sampler reintenta con backoff. |
| Un colector aparece `disabled` | Falló 10 veces seguidas; reinicia el daemon tras corregir la causa. |
| `/ready` devuelve 503 | El sampler no ha producido snapshot o el último está viejo; revisa `collectors` en `/api/v1/info`. |
| `/gpus` devuelve `[]` | No hay driver/GPU compatible con `sysinfo`; la capacidad sigue anunciada en `/info`. |
| `/batteries` devuelve `[]` | No hay `/sys/class/power_supply` o no hay baterías; es normal en un servidor. |
| `cmdline` o `user` aparecen en `null` | Es el default de `[privacy]`; habilítalos explícitamente si los necesitas. |
| Procesos de otros usuarios sin nombre/cmdline | Limitación de permisos de Linux; el agente no eleva privilegios. |
| `dpkg -i` avisa de que falta systemd | El paquete solo recomienda systemd; el binario se instala igual. Instala systemd para usar la unidad. |
| El servicio no arranca tras el paquete | `journalctl -u hostmetrics -o cat`; comprueba permisos de `/var/lib/hostmetrics` y `/etc/hostmetrics/config.toml`. |
| `systemd-analyze security` sube de 1.9 | Un drop-in local está relajando la unidad; compara con `packaging/systemd/hostmetrics.service`. |
| El `.deb` no es reproducible | Usa el mismo binario, el mismo `SOURCE_DATE_EPOCH` y la misma versión de `dpkg-deb`. |

## Límites conocidos

- Linux únicamente; no hay soporte de Windows ni macOS en v1.
- GPU: uso y memoria vía `sysinfo`; temperatura y potencia quedan en `null`.
- E/S de disco: se cuenta por dispositivo de bloque completo y se repite por
  cada punto de montaje; no se suma dos veces.
- Apps: se agrupan por ejecutable o nombre; binarios homónimos pueden
  colisionar. Los hilos de kernel aparecen como procesos.
- `/ready` usa un umbral fijo basado en la cadencia máxima; no mide la salud de
  cada colector.
- La privacidad se aplica al arrancar; cambiarla exige reiniciar el daemon.
- Rate limit de pairing en memoria: se reinicia con el proceso.
- SSE es solo para primer plano; Android Doze puede suspenderlo.
- Sin historial, Prometheus, Web UI, control de procesos ni administración
  remota.
- El binario aarch64 se compila y se inspecciona en CI, pero no se ejecuta sin
  hardware ARM o emulación.

## Seguridad

- Read-only: no hay endpoints para matar procesos ni cambiar configuración.
- LAN o VPN: el bind por defecto es loopback; `lan = true` es un opt-in.
- Sin CORS, OAuth, OIDC ni mTLS; el modelo es pairing local + bearer token.
- Tokens opacos con SHA-256 en reposo; el token y el código de pairing nunca se
  registran en logs ni auditoría.
- TLS 1.2/1.3 con Rustls y `ring`; certificado autofirmado con pinning en la
  app.
- Hardening systemd sin capacidades y con filtro de syscalls.
- La superficie de administración es un socket Unix local `0600`.
- Dependencias auditadas con `cargo-deny` y `cargo-audit`; parsers y entradas
  cubiertos por fuzz targets.
