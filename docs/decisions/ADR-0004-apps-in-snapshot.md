# ADR-0004: Agrupación de apps dentro del colector de procesos

- **Estado:** aceptado
- **Fecha:** 2026-12-09

## Contexto

La app Android necesita una vista por aplicación (CPU y memoria sumadas,
PIDs y nombre), equivalente a la jerarquía de GNOME Resources. El modelo ya
tenía `AppGroup`, pero `Snapshot` no exponía ninguna lista de apps y M1 no
las calculaba. El colector de procesos ya recorre la tabla completa cada dos
segundos.

## Decisión

- Añadir `apps: Vec<AppGroup>` a `Snapshot` con `#[serde(default)]`. El campo
  es aditivo, así que `SCHEMA_VERSION` sigue en `1`; los clientes que no lo
  conozcan lo ignoran.
- Calcular la agrupación en el **mismo barrido** del `ProcessCollector`, no en
  un colector aparte ni en el handler. Se declara `Capability::App` junto a
  `Capability::Process` y `merge.rs` copia `apps` solo cuando esa capacidad
  está presente.
- La clave estable es la ruta del ejecutable cuando existe; si no, el nombre
  normalizado a minúsculas. El nombre visible es el nombre del archivo del
  ejecutable o el nombre del proceso.
- Orden determinista: CPU descendente, memoria descendente, `id` ascendente.
  El handler `/api/v1/apps` vuelve a aplicar el mismo orden para que el
  contrato no dependa del colector.
- `collectors.apps` puede desactivarse, pero exige
  `collectors.processes.enabled = true` porque reutiliza su barrido.

## Consecuencias

- Una sola lectura de la tabla de procesos alimenta procesos y apps; no hay
  doble coste ni dos listas que puedan divergir.
- `/snapshot`, SSE y `/api/v1/apps` comparten exactamente la misma agrupación.
- El snapshot crece con una entrada por ejecutable, no por proceso.
- Un proceso sin ejecutable legible se agrupa por nombre; puede haber
  colisiones entre binarios homónimos, documentado como limitación.

## Alternativas descartadas

- Calcular apps al vuelo en el handler: duplica el coste por petición, no
  aparece en `/snapshot` ni en SSE y obliga a repetir el orden en cada
  consumidor.
- Un colector propio con otro `sysinfo::System`: duplica la tabla de procesos
  y puede mostrar datos incoherentes entre secciones.
