# Operación

## Archivos y permisos

| Ruta | Contenido | Modo |
|---|---|---|
| `~/.config/hostmetrics/config.toml` o `--config` | Configuración TOML. | `0600` |
| `<data_dir>/hostmetrics.redb` | Dispositivos, tokens y pairing. | `0600` |
| `<data_dir>/audit.jsonl` | Auditoría JSONL. | `0600` |
| `<data_dir>/tls/cert.pem` | Certificado autofirmado. | `0600` |
| `<data_dir>/tls/key.pem` | Clave privada. | `0600` |
| `<data_dir>/control.sock` | Administración local. | `0600` |

El directorio de datos y `tls/` se crean con `0700`. El `data_dir` por defecto
es `$XDG_DATA_HOME/hostmetrics` o `~/.local/share/hostmetrics`. Usa siempre una
ruta absoluta en `storage.data_dir`; el daemon rechaza rutas relativas.

## Instalación como usuario

```bash
hostmetrics init
hostmetrics run
```

`init` crea configuración, base de datos, audit log y certificado, e imprime
el fingerprint. `run` bloquea la terminal y registra JSON por stderr.

## Instalación con systemd

La unidad base vive en `packaging/systemd/hostmetrics.service` y el usuario en
`packaging/sysusers.d/hostmetrics.conf`. Para una instalación de sistema:

```bash
sudo install -m 0644 packaging/sysusers.d/hostmetrics.conf /etc/sysusers.d/hostmetrics.conf
sudo systemd-sysusers
sudo install -m 0644 packaging/systemd/hostmetrics.service /etc/systemd/system/hostmetrics.service
sudo hostmetrics init --config /etc/hostmetrics/config.toml --data-dir /var/lib/hostmetrics
sudo chown -R hostmetrics:hostmetrics /var/lib/hostmetrics
sudo chown hostmetrics:hostmetrics /etc/hostmetrics/config.toml
sudo systemctl daemon-reload
sudo systemctl enable --now hostmetrics
```

`init` se ejecuta como root para poder escribir en `/etc` y `/var/lib`, pero
el servicio corre como `hostmetrics`. El `chown` es obligatorio: los archivos
se crean con `0600` y el usuario del servicio debe ser su propietario. Una
alternativa es crear la configuración y el estado como el propio usuario
`hostmetrics` antes de arrancar el servicio.

El servicio usa `StateDirectory=hostmetrics` y `ConfigurationDirectory=hostmetrics`.
La configuración debe apuntar `storage.data_dir` a `/var/lib/hostmetrics`.

## Pairing y dispositivos

Mientras el daemon corre, la CLI habla con él por el socket local. No abre la
base de datos directamente.

```bash
sudo -u hostmetrics hostmetrics --config /etc/hostmetrics/config.toml pair
sudo -u hostmetrics hostmetrics --config /etc/hostmetrics/config.toml devices
sudo -u hostmetrics hostmetrics --config /etc/hostmetrics/config.toml devices --revoke <uuid>
```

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
- Eventos M1: `server_started`, `pairing_created`, `pairing_succeeded`,
  `pairing_failed`, `pairing_rate_limited`, `auth_failed`, `device_revoked`,
  `server_stopped`.

La auditoría nunca incluye tokens ni códigos de pairing.

## Apagado

`SIGINT` y `SIGTERM` inician un apagado ordenado: se deja de aceptar tráfico,
se drenan las peticiones en curso hasta 10 segundos, se detiene el sampler,
se cierra el socket local y se escribe `server_stopped`.

## Copia de seguridad

Con el daemon detenido, copia `hostmetrics.redb` y `audit.jsonl`. La clave
privada TLS no debe copiarse a ubicaciones sin cifrar. Restaurar una copia
antigua de la base de datos invalida los tokens emitidos después.

## Diagnóstico

| Síntoma | Comprobación |
|---|---|
| `hostmetrics pair` falla con "daemon is not running" | `systemctl status hostmetrics`; comprueba la ruta del socket. |
| `curl` rechaza el certificado | Usa `-k` o fija el fingerprint; el certificado es autofirmado. |
| 401 tras cambiar de red | La IP nueva no está en los SANs; regenera el certificado y vuelve a hacer pairing. |
| Un colector aparece `degraded` | `GET /api/v1/info` muestra `last_error`; el sampler reintenta con backoff. |
| Un colector aparece `disabled` | Falló 10 veces seguidas; reinicia el daemon tras corregir la causa. |
| Procesos de otros usuarios sin nombre/cmdline | Limitación de permisos de Linux; el agente no eleva privilegios. |
