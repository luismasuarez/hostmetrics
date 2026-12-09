# ADR-0014: Onboarding QR-first en tres pasos

- **Estado:** aceptado
- **Fecha:** 2026-12-09

## Contexto

El pairing manual obliga a teclear una URL, un fingerprint SHA-256 de 32 bytes
y un código de 12 caracteres hexadecimales. Además, una instalación para LAN
exigía editar el TOML y habilitar el servicio a mano. El resultado era una
superficie de puesta en marcha de cinco o más pasos, con alta probabilidad de
error al transcribir el fingerprint.

## Decisión

- **`hostmetrics pair` renderiza un QR por defecto** con el payload que ya
  consume la app: `{v, url, fingerprint_sha256, code}`. Se puede desactivar con
  `--no-qr` y el texto sigue mostrando código, URL y fingerprint.
- **Nuevo `hostmetrics onboard`**: un solo comando que
  - activa `lan = true` y ajusta el bind a `0.0.0.0` si era loopback;
  - inicializa configuración, base de datos y certificado (incluye las IPs
    locales en los SANs);
  - entrega config y estado al usuario `hostmetrics` (`root:hostmetrics 0640`
    para el TOML);
  - habilita y arranca `hostmetrics.service` si existe systemd;
  - espera el socket de administración y crea el par con QR.
- **Superficie de tres pasos**: instalar el `.deb`, ejecutar
  `sudo hostmetrics onboard` y escanear el QR con la app.
- **Escotillas**: `--url` fuerza la URL del QR (LAN, Tailscale, hostname),
  `--no-start` solo configura, `--no-qr` muestra el código sin QR y `--json`
  emite el payload para scripts.
- El QR se fuerza a negro sobre blanco cuando la salida es un terminal, para
  que sea legible en temas oscuros. No se escribe en logs ni en disco.

## Consecuencias

- La app no necesita teclear el fingerprint ni la URL en el caso normal.
- Un operador sin systemd (contenedor, usuario sin root) recibe instrucciones
  claras en lugar de un fallo opaco: `onboard --no-start` más `pair`.
- `onboard` ejecuta `systemctl`, `chown` y `chmod` locales; es una acción de
  administración local, coherente con la decisión de no exponer administración
  remota.
- Se añade la dependencia `qrcode` sin la feature `image`, solo render Unicode.
- El QR contiene el código de pairing temporal: cualquiera que vea la terminal
  puede emparejar durante 5 minutos, igual que quien vea el código impreso.

## Alternativas descartadas

- **Exigir `qrencode` externo**: añade un paso y una dependencia del sistema;
  el agente ya puede renderizar el QR.
- **Deep link `hostmetrics://pair?...`**: enlaces con credenciales en el
  historial del navegador/OS y peor control de errores.
- **NFC**: no disponible en todos los equipos y añade complejidad nativa.
- **Servir una página web de pairing**: amplía la superficie HTTP y introduce
  una sesión sin autenticar que el diseño actual evita.
- **Configurar LAN por defecto**: rompe la decisión de loopback por defecto.
