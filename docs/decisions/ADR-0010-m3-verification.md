# ADR-0010: Verificación de M3 con benches, fuzz y testssl.sh

- **Estado:** aceptado
- **Fecha:** 2026-12-09

## Contexto

M3 exige benchmarks reproducibles, fuzz de parsers y superficies de entrada, y
una auditoría TLS del certificado autofirmado. Estas verificaciones deben
compilar en CI, pero las campañas largas de fuzz y la auditoría TLS no deben
alargar cada PR ni depender de hardware especial.

## Decisión

- **Benchmarks:** crate propio `hostmetrics-benches` con Criterion 0.8. Cubre
  parsers puros y el trabajo por tick del sampler: colección con
  `FakeCollector`, `merge` por capacidades y serialización JSON del snapshot.
  CI compila con `cargo bench --workspace --no-run`; la ejecución completa es
  manual y no necesita GPU ni baterías.
- **Fuzz:** crate separado `fuzz/` con `cargo-fuzz` y `libfuzzer-sys`. Targets
  para `/proc/meminfo`, `/proc/diskstats`, `uevent` de batería, pairing/HMAC,
  configuración TOML y JSON de la API. Hay corpus inicial versionado. CI
  instala nightly y ejecuta `cargo +nightly fuzz build`; las campañas con
  presupuesto de tiempo son manuales.
- **TLS:** `scripts/tls-audit.sh` arranca el daemon en loopback y ejecuta
  `testssl.sh` con `--protocols --ciphers --server-defaults --headers`. Se
  documenta el resultado esperado y el obtenido. No se valida el certificado
  contra una CA porque el diseño es autofirmado con pinning.
- **Reproducibilidad:** los comandos, versiones y salidas clave se guardan en
  `docs/validation/m3.md`.

## Consecuencias

- CI detecta roturas de compilación en benches y fuzz, no solo en tests.
- Las superficies de entrada tienen un camino de fuzzing sin convertir cada PR
  en una campaña larga.
- Los benchmarks no dependen del hardware real porque usan fixtures y un
  colector falso.
- La auditoría TLS es reproducible en local y en CI, pero depende de que
  `testssl.sh` y `openssl` estén disponibles.
- El corpus inicial no sustituye a campañas prolongadas antes de una release.

## Alternativas descartadas

- Ejecutar fuzz completo en cada PR: coste y ruido innecesarios.
- Benchmarks con hardware real: no reproducibles y no disponibles en CI.
- Validar TLS solo con `openssl s_client`: útil para smoke, pero no cubre
  protocolos, cifrados y defaults como `testssl.sh`.
- Añadir testssl.sh como dependencia del repositorio: se prefiere una
  herramienta externa invocada por script.
