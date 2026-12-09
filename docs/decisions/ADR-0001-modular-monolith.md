# ADR-0001: Monolito modular con arquitectura hexagonal

- **Estado:** aceptado
- **Fecha:** 2026-12-08

## Contexto

Hostmetrics es un agente que corre en un único host Linux y expone métricas a
una app Android. El dominio incluye colectores del sistema, autenticación,
almacenamiento local y una API HTTP. Se quiere modularidad para añadir
colectores y adaptar comportamientos, sin asumir el coste operativo de
microservicios.

## Decisión

Usar un **monolito modular** con **puertos y adaptadores**:

- `hostmetrics-model` contiene tipos puros, sin I/O.
- `hostmetrics-plugin-api` define el puerto `Collector`.
- `hostmetrics-core` orquesta el sampler y las políticas.
- `hostmetrics-collectors`, `hostmetrics-auth` y `hostmetrics-storage` son
  adaptadores.
- `hostmetrics-server` adapta el dominio a HTTP.
- `hostmetrics-daemon` es el composition root y el único binario.

Las dependencias apuntan hacia dentro: el dominio no conoce axum, sysinfo ni
redb.

## Consecuencias

- Un solo proceso y un solo binario; instalación y operación simples.
- Los colectores y repositorios se pueden sustituir en tests.
- Los límites entre crates se verifican con el compilador.
- No hay plugins dinámicos en v1; la extensión es por compilación y
  configuración. Se evita el coste de ABI/WASM antes de tener un caso real.

## Alternativas descartadas

- Microservicios: coste operativo innecesario para un host.
- Un único crate: pierde la dirección de dependencias y la testabilidad.
- Plugins dinámicos: ABI frágil y superficie de seguridad prematura.
