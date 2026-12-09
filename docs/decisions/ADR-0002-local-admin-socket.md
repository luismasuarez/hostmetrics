# ADR-0002: Administración local por socket Unix

- **Estado:** aceptado
- **Fecha:** 2026-12-09

## Contexto

redb abre el archivo con un bloqueo exclusivo por proceso. `hostmetrics pair`
y `hostmetrics devices` necesitan escribir en la misma base de datos que el
daemon en ejecución, así que no pueden abrirla directamente sin fallar o
requerir detener el servicio. Además, el modelo de seguridad exige que la
administración sea exclusivamente local.

## Decisión

El daemon escucha un socket Unix en `<data_dir>/control.sock` con permisos
`0600`. La CLI se conecta a él con peticiones JSON de una línea:

```json
{"command":"pair","device_name":"Pixel"}
{"command":"devices"}
{"command":"revoke","device_id":"<uuid>"}
```

- Una petición por conexión; máximo 8 KiB.
- La respuesta es un objeto JSON con `ok`, `pairing`, `devices` o `error`.
- El socket se elimina de forma ordenada al apagar.
- Al arrancar, un socket existente se reemplaza solo si nadie responde en él.
- No hay endpoint HTTP de administración.

## Consecuencias

- La CLI funciona con el daemon en marcha sin compartir el archivo redb.
- No se abre superficie de administración en la red.
- El operador debe pertenecer al mismo usuario que el daemon (con systemd,
  `sudo -u hostmetrics`).
- El protocolo es interno y no forma parte del contrato de la API Android.

## Alternativas descartadas

- Abrir redb desde dos procesos: redb no lo soporta para escritura.
- Endpoint HTTP administrativo: amplía la superficie remota y contradice
  “admin solo local”.
- Archivo de órdenes vigilado por el daemon: más latencia, estados parciales y
  problemas de permisos.
