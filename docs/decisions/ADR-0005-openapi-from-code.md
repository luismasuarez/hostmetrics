# ADR-0005: OpenAPI 3.1 generado desde el código

- **Estado:** aceptado
- **Fecha:** 2026-12-09

## Contexto

M2 exige un contrato OpenAPI 3.1 verificable y un gate que detecte derivas.
Mantener un `openapi.json` escrito a mano se desincroniza en cuanto cambia un
handler o un DTO. Además, el modelo debe seguir siendo puro y el generador no
puede abrir redb ni arrancar el daemon.

## Decisión

- Usar `utoipa` 6.0 y `utoipa-axum` 0.3; cada handler lleva `#[utoipa::path]`
  y el router se construye con `OpenApiRouter`, de modo que las rutas de axum
  y las del documento salen de la misma declaración.
- Los `ToSchema` de los tipos de dominio viven en `hostmetrics-model` detrás
  de la feature opcional `schema`. El modelo sigue sin I/O ni dependencias de
  HTTP; la feature solo añade metadatos de esquema y la activa
  `hostmetrics-server`. Es la única forma de tener una fuente única de verdad
  sin duplicar los ~25 tipos del dominio en DTOs que se desincronizan.
- Los tipos propios del servidor (`InfoResponse`, `ProcessPage`, `PairRequest`,
  `PairResponse`, `DeviceDto`, `CollectorStatusResponse`, `ProblemDetails`)
  son DTOs con `ToSchema` en `hostmetrics-server`.
- Esquema de seguridad `bearer_auth` (HTTP bearer) y errores documentados como
  `application/problem+json`.
- `cargo xtask openapi` escribe `openapi/openapi.json` con JSON pretty y orden
  estable; `cargo xtask openapi --check` falla si el archivo difiere. La tarea
  solo compila `hostmetrics-server`, nunca abre la base de datos.
- `GET /openapi.json` es público y sirve el mismo JSON que el gate genera.

## Consecuencias

- El contrato no puede derivar del router sin que falle el gate.
- `hostmetrics-model` gana una dependencia opcional de compilación
  (`utoipa`), no de runtime para los consumidores que no activan `schema`.
- `xtask` depende de `hostmetrics-server`; el binario de automatización crece,
  pero no se distribuye.
- CI ejecuta `cargo xtask openapi --check` junto a los demás gates.

## Alternativas descartadas

- Duplicar todos los tipos del modelo como DTOs del servidor: más código y
  riesgo alto de que el documento y la respuesta real diverjan.
- Escribir el JSON a mano: pierde la verificación automática.
- Generar el documento arrancando el daemon: abre redb, requiere configuración
  y hace el gate lento y frágil.
