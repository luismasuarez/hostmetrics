# ADR-0007: Paquete `.deb` reproducible sin cargo-deb

- **Estado:** aceptado
- **Fecha:** 2026-12-09

## Contexto

M3 necesita un `.deb` instalable con binario, unidad systemd, usuario de
sistema, configuración de ejemplo, permisos, dependencias y notas de upgrade.
El roadmap admitía `cargo-deb` “o equivalente”. El paquete debe poder
construirse en CI y validarse en un entorno limpio, y el resultado debe ser
reproducible para detectar cambios accidentales.

## Decisión

Usar un script propio, `packaging/debian/build-deb.sh`, sobre `dpkg-deb`:

- El binario que se empaqueta es el build **musl estático** para que el paquete
  no dependa de la glibc del host.
- El árbol de staging se construye desde rutas explícitas del repositorio:
  binario, unidad, `sysusers.d`, `tmpfiles.d`, conffile, documentación,
  scripts de mantenimiento y `md5sums`.
- `SOURCE_DATE_EPOCH` (por defecto, la fecha del último commit) fija las
  fechas; `find -exec touch` normaliza cada entrada y
  `dpkg-deb --root-owner-group` fija propietario y grupo.
- `/etc/hostmetrics/config.toml` es un conffile `root:hostmetrics 0640`. El
  `postinst` no lo reescribe: inicializa la base de datos y el certificado con
  una copia temporal de la configuración.
- El paquete solo `Recommends: systemd`; en contenedores sin systemd el
  `postinst` omite los pasos que dependen de él y el binario queda disponible.
- No se habilita ni se arranca el servicio automáticamente.

## Consecuencias

- No se añade una herramienta externa ni una versión de `cargo-deb` a la cadena
  de build; el script usa `dpkg-deb`, disponible en Debian/Ubuntu.
- Dos builds del mismo binario y `SOURCE_DATE_EPOCH` producen el mismo SHA-256;
  CI lo comprueba.
- El mantenimiento de `control`, `conffiles`, `md5sums` y scripts es explícito;
  no hay magia de `debhelper`.
- El paquete está pensado para Debian/Ubuntu; otras distribuciones pueden
  reutilizar el binario musl y la unidad systemd.
- La reproducibilidad depende también de que el binario de entrada sea el
  mismo; el script no reconstruye Rust.

## Alternativas descartadas

- `cargo-deb`: cómodo, pero añade una dependencia de build y menos control
  sobre fechas, propietarios y `md5sums`. Sigue siendo una alternativa válida
  si en el futuro se estandariza su metadata.
- `debhelper`/`dh`: pensado para paquetes fuente Debian completos; sobra para
  un binario único con unidad systemd.
- Empaquetar el binario glibc: obliga a fijar una versión mínima de libc y
  rompe la instalación en hosts más antiguos.
