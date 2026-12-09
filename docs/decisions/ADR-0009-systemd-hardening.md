# ADR-0009: Hardening systemd sin cegar GPU ni procesos

- **Estado:** aceptado
- **Fecha:** 2026-12-09

## Contexto

El agente corre como usuario dedicado y solo necesita leer métricas y escribir
su estado. Un hardening agresivo reduce la exposición, pero varias opciones
de systemd ocultan justo las fuentes de datos: `/proc/stat`, la tabla de
procesos, `/sys/class/power_supply` y los nodos de GPU. El resultado debe
medirse con `systemd-analyze security` y no puede impedir el arranque en hosts
sin GPU.

## Decisión

La unidad base aplica:

- Identidad y privilegios: `User`/`Group=hostmetrics`, `NoNewPrivileges`,
  `CapabilityBoundingSet=`, `AmbientCapabilities=`, `UMask=0077`.
- Sistema de archivos: `ProtectSystem=strict`, `ProtectHome`, `PrivateTmp`,
  `StateDirectory`, `ConfigurationDirectory`.
- Kernel y reloj: `ProtectClock`, `ProtectControlGroups`, `ProtectHostname`,
  `ProtectKernelLogs`, `ProtectKernelModules`, `ProtectKernelTunables`.
- Red y syscalls: `RestrictAddressFamilies=AF_INET AF_INET6 AF_UNIX`,
  `RestrictNamespaces`, `RestrictRealtime`, `RestrictSUIDSGID`,
  `LockPersonality`, `SystemCallArchitectures=native`,
  `SystemCallFilter=@system-service`, `SystemCallErrorNumber=EPERM`.

No se activan:

- `PrivateDevices` ni `DevicePolicy=closed`: ocultarían `/dev/dri` y los nodos
  NVIDIA que `sysinfo` necesita para GPU.
- `ProtectProc=invisible` ni `ProcSubset=pid`: ocultarían la tabla de procesos
  y `/proc/stat`; el colector de procesos pasaría a ver solo el propio agente.
- `MemoryDenyWriteExecute`: algunos drivers propietarios de GPU generan código
  ejecutable. Se documenta un drop-in explícito si hiciera falta, pero la
  unidad base no lo activa.

La ausencia de GPU no es un error: `/gpus` devuelve `[]` y la capacidad se
marca como no disponible.

## Consecuencias

- `systemd-analyze security --offline=yes` da una exposición de **1.9 (OK)** y
  CI falla si supera 3.0.
- El agente conserva acceso de lectura a las fuentes que necesita y sigue
  arrancando en servidores sin GPU ni batería.
- El operador puede endurecer más con drop-ins si conoce su hardware, a cambio
  de perder secciones de métricas.
- No se usa `ProtectProc`, así que el agente ve la tabla de procesos que el
  kernel le permita; los procesos de otros usuarios siguen sujetos a permisos.

## Alternativas descartadas

- Hardening máximo sin excepciones: rompe GPU, CPU y procesos.
- `PrivateDevices=true` con `DeviceAllow` para cada GPU: frágil ante drivers y
  nodos variables; se prefiere no ocultar dispositivos.
- No medir la exposición: el resultado quedaría sin verificación reproducible.
