# ADR-0008: Builds musl estáticos con cargo-zigbuild

- **Estado:** aceptado
- **Fecha:** 2026-12-09

## Contexto

La v1 soporta Linux x86_64 y aarch64. Publicar solo binarios glibc obliga a
compilar en la versión más antigua de la distribución objetivo y a mantener
toolchains nativas para ARM. `ring` y Rustls incluyen código específico de
arquitectura, así que el cross-build debe demostrar que TLS sigue enlazando.

## Decisión

- Targets oficiales de release: `x86_64-unknown-linux-musl` y
  `aarch64-unknown-linux-musl`.
- Compilación con `cargo-zigbuild` y Zig como linker y compilador C cruzado.
  Zig aporta las cabeceras y el enlazador de musl sin depender de un sysroot
  del host.
- CI instala Zig con `setup-zig`, `cargo-zigbuild` con `--locked`, añade el
  target con `rustup` y compila `hostmetrics-daemon` en release.
- El artefacto se inspecciona con `file`: debe ser un ELF estático. El binario
  x86_64 se ejecuta con `scripts/smoke-tls.sh`, que arranca el daemon, consulta
  `/health`, `/ready` y `/openapi.json`, y comprueba TLS 1.2 y el rechazo de
  TLS 1.1.
- aarch64 se valida por compilación e inspección del ELF; no se ejecuta en CI
  porque no hay hardware ARM.
- Fallback documentado: build GNU para el `.deb` o `cross` con su imagen
  oficial. El contrato HTTP no cambia entre variantes.

## Consecuencias

- Los binarios no dependen de la glibc del host ni de bibliotecas del sistema.
- `ring` se compila para ambas arquitecturas; un fallo de enlazado o de
  ensamblador rompe CI antes de publicar.
- El binario estático es algo mayor y no recibe actualizaciones de libc del
  host; el trade-off es aceptable para un agente autocontenido.
- Zig es una dependencia de build, no de runtime.
- La matriz de CI duplica el tiempo de compilación de release.

## Alternativas descartadas

- Solo glibc: frágil entre distribuciones y versiones.
- `cross` con Docker: funciona, pero exige Docker en el runner y descarga una
  imagen grande; se deja como fallback.
- Compilación nativa en runners ARM: más costosa y menos disponible.
- `musl-gcc` del sistema: requiere instalar toolchains por arquitectura y no
  cubre aarch64 en un runner x86_64.
