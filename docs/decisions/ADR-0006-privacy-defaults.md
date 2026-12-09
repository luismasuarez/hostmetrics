# ADR-0006: Política de redacción por defecto

- **Estado:** aceptado
- **Fecha:** 2026-12-09

## Contexto

Un snapshot puede contener datos personales: líneas de comandos con rutas,
tokens o nombres de archivos; usuarios propietarios de procesos; direcciones
IP y MAC de las interfaces. La app necesita contexto para diagnosticar la red,
pero el agente no debe exponer más de lo imprescindible por defecto.

## Decisión

La sección `[privacy]` del TOML controla cuatro interruptores:

| Campo | Default | Razón |
|---|---|---|
| `redact_cmdline` | `true` | Las líneas de comandos suelen contener rutas y secretos. |
| `redact_users` | `true` | Identifica personas y cuentas del host. |
| `redact_ips` | `false` | Necesarias para diagnosticar conectividad; se pueden ocultar. |
| `redact_macs` | `true` | Identificador estable del dispositivo; rara vez aporta diagnóstico. |

- La redacción se aplica en los colectores (`ProcessCollector`,
  `NetworkCollector`), no en el handler. Así `/snapshot`, SSE y los endpoints
  por sección ven exactamente los mismos datos redactados.
- Con `redact_cmdline` o `redact_users` activos, los campos quedan en `null` y
  ni siquiera se solicitan a `sysinfo`, reduciendo trabajo y exposición.
- Con `redact_ips` activo, `ip_addresses` queda vacío; con `redact_macs`,
  `mac_address` queda en `null`.
- No hay forma de saltarse la política por petición: es configuración del
  operador y requiere reiniciar el daemon.

## Consecuencias

- El comportamiento por defecto es seguro y coherente con M1 (cmdline y
  usuarios ya ocultos).
- La app sigue pudiendo mostrar diagnóstico de red sin configuración extra.
- Un operador que necesite depurar comandos debe habilitarlo explícitamente y
  asumir el riesgo.
- La auditoría y los logs nunca incluyen estos campos, independientemente de
  la política.

## Alternativas descartadas

- Ocultar también las IPs por defecto: rompe la vista de red de la app y obliga
  a configurar antes de usarla.
- Redactar en el servidor: los datos sensibles seguirían presentes en memoria
  y en el snapshot compartido por SSE.
- Añadir un parámetro de consulta para desactivar la redacción: amplía la
  superficie y permite saltarse la política desde un cliente.
