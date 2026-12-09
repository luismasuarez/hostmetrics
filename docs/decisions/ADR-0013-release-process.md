# ADR-0013: Release v0.1.0 desde tags y firma fuera del repositorio

- **Estado:** aceptado
- **Fecha:** 2026-12-09

## Contexto

M5 publica la primera versión: binarios musl, `.deb` y APK. Hay que decidir
cómo se versiona, qué artefactos se distribuyen, dónde vive la clave de firma
Android y qué se automatiza en CI sin exponer secretos.

## Decisión

- **Un solo número de versión** en `Cargo.toml` y
  `android/app/build.gradle.kts`; los tags son `v<major>.<minor>.<patch>`.
- **Release por tag**: `.github/workflows/release.yml` se dispara con `v*`,
  construye bins musl x86_64/aarch64, el `.deb` amd64 y el APK/AAB Android, y
  publica todo con `SHA256SUMS` en un GitHub Release.
- **APK de release con R8 y recursos reducidos**; el APK de debug no se
  distribuye.
- **Firma Android fuera del repositorio**: el keystore y sus contraseñas viven
  en `~/.config/hostmetrics/android-release.properties` (0600) o en el archivo
  que apunte `HOSTMETRICS_KEYSTORE_PROPERTIES`. CI los recibe como secretos y
  los materializa en `$RUNNER_TEMP`.
- **Sin secretos, el build sigue siendo válido pero sin firmar**: el workflow
  publica `app-release-unsigned.apk` y lo deja explícito en el log. Así un
  fork o un PR no necesitan la clave.
- **El `.deb` se construye con el binario musl** y conserva la reproducibilidad
  ya validada en M3.
- **Rollback por parche**: no se reutiliza un tag publicado.

## Consecuencias

- Publicar es `git push origin v0.1.0`; no hay pasos manuales de empaquetado.
- La clave de firma nunca entra en git ni en logs; rotarla obliga a subir la
  versión de la app porque cambia la firma.
- El APK sin firmar no es instalable en un dispositivo normal; es un artefacto
  de CI, no de distribución.
- R8 puede romper serialización o reflexión; el workflow ejecuta
  `assembleRelease` y la release incluye un smoke test manual en dispositivo.
- Las releases de Android no se pueden actualizar automáticamente en v1; el
  usuario instala el APK nuevo.
- El fingerprint TLS del agente y el certificado de firma del APK son
  independientes y no deben confundirse.

## Alternativas descartadas

- **Publicar el APK de debug**: no es reproducible ni apto para distribución, y
  no valida R8.
- **Guardar el keystore en el repositorio**: filtración de credenciales y
  rotación costosa.
- **Firmar siempre en CI con una clave compartida en texto plano**: un fork o
  un PR podría firmar artefactos con la identidad del proyecto.
- **AAB únicamente**: obliga a pasar por Play; para sideload y pruebas se
  necesita un APK.
- **Versionar solo el agente**: la app y el contrato v1 deben avanzar juntos y
  detectarse en el mismo tag.
