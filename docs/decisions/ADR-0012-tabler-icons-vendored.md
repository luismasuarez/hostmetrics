# ADR-0012: Iconografía Tabler vendorizada como `ImageVector`

- **Estado:** aceptado
- **Fecha:** 2026-12-09

## Contexto

El diseño de la app usa 22 iconos outline (Tabler Icons 3.56.0). Las opciones
iniciales eran `material-icons-extended`, una librería comunitaria de Tabler o
convertir los SVG a `ImageVector` en el propio repositorio.

`material-icons-extended` resuelve un AAR de 35,7 MB y el proyecto solo usa 22
iconos; además el release no tiene R8 activado, así que ese peso no se recorta.
Las librerías comunitarias de Tabler publicadas hasta la fecha empaquetan
versiones antiguas del set (sin `cpu`, `network` o `topology-star-3`) o
dependen de Compose Multiplatform por delante del BOM del proyecto.

## Decisión

- **Vendorizar 22 iconos** outline en `android/app/src/main/java/dev/hostmetrics/app/ui/icons/`
  como `ImageVector` generados una sola vez con `s2c`
  (`dev.tonholo.s2c:svg-to-compose`).
- Conservar los **SVG fuente** en `android/tools/tabler-icons/svg/` para que la
  regeneración sea reproducible.
- Eliminar `material-icons-extended` del catálogo de dependencias.
- Registrar la licencia MIT de Tabler en `THIRD_PARTY_NOTICES.md` y en
  `android/app/src/main/assets/licenses/tabler-icons.txt`.

## Consecuencias

- Cero dependencias nuevas en Gradle y solo entra en el APK lo que se usa.
- Los nombres y trazos coinciden exactamente con el set actual de Tabler.
- Regenerar un icono es manual: editar el SVG y volver a ejecutar `s2c`; no hay
  tarea Gradle que lo automatice.
- Si se añaden iconos, hay que actualizar el aviso de licencia y el inventario
  de SVG.

## Alternativas descartadas

- `material-icons-extended`: 35,7 MB para 22 iconos; no hay minificación que lo
  reduzca en el build actual.
- `br.com.devsrsouza.compose.icons:tabler-icons`: empaqueta Tabler 1.39.1
  (2022) y no incluye los iconos necesarios.
- Fork `io.github.lyxnx`: set actual, pero depende de Compose Multiplatform
  1.12.2, fuera del BOM y del `lifecycle` del proyecto.
- Vector drawables XML: añade una capa de recursos y un importador interactivo
  sin ventaja sobre `ImageVector`.
- Plugin Valkyrie: su tabla de compatibilidad arranca en AGP 9.x y el proyecto
  usa AGP 8.13.
