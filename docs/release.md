# Release

Proceso de publicación de la v0.2.0 y siguientes. La versión vive en
`Cargo.toml` (`[workspace.package].version`) y en
`android/app/build.gradle.kts` (`appVersionName`/`appVersionCode`).

## Artefactos

Un tag `v*` dispara `.github/workflows/release.yml` y publica en GitHub
Releases:

| Artefacto | Origen |
|---|---|
| `hostmetrics-x86_64-unknown-linux-musl` | binario estático |
| `hostmetrics-aarch64-unknown-linux-musl` | binario estático |
| `hostmetrics_<version>-1_amd64.deb` | paquete Debian (binario musl) |
| `hostmetrics-android-<version>.apk` | app Android firmada |
| `hostmetrics-android-<version>-unsigned.apk` | app sin keystore en CI |
| `hostmetrics-android-<version>.aab` | bundle Android |
| `SHA256SUMS` | checksums de todo lo anterior |

No se publica el APK de debug. Si el tag no tiene secretos de firma, el APK
sale **sin firmar** y el workflow lo avisa en el log; no es instalable fuera de
`adb install` con verificación desactivada.

## Antes de etiquetar

1. `main` en verde en CI: `fmt`, `clippy`, tests Rust, Android, `.deb`
   reproducible, musl, benches, fuzz build y hardening systemd.
2. `Cargo.toml` y `android/app/build.gradle.kts` con la misma versión.
3. `CHANGELOG.md` con la sección `[<version>]`.
4. `./gradlew assembleRelease` en local (con o sin firma) para validar R8.

## Tag y publicación

```bash
git tag -a v0.2.0 -m "Hostmetrics 0.2.0"
git push origin v0.2.0
```

El workflow construye los artefactos y crea la release con notas generadas.
Para rehacer una release, borra la release en GitHub y vuelve a ejecutar el
job del tag desde Actions.

## Firma Android

La firma vive fuera del repositorio. En local:

```bash
mkdir -p ~/.config/hostmetrics
keytool -genkeypair -v \
  -keystore ~/.config/hostmetrics/android-release.jks \
  -alias hostmetrics -keyalg RSA -keysize 4096 -validity 10000 \
  -storetype PKCS12 -dname "CN=Hostmetrics, OU=Android, O=Hostmetrics, C=ES"
```

Guarda las contraseñas en
`~/.config/hostmetrics/android-release.properties` (permisos `0600`):

```properties
storeFile=/home/<usuario>/.config/hostmetrics/android-release.jks
storePassword=<contraseña>
keyAlias=hostmetrics
keyPassword=<contraseña>
```

`build.gradle.kts` lee ese archivo por defecto, o el que indique
`HOSTMETRICS_KEYSTORE_PROPERTIES`. Sin archivo, el build de release sale sin
firmar.

En CI, configura estos secretos del repositorio:

| Secreto | Valor |
|---|---|
| `ANDROID_KEYSTORE_BASE64` | `base64 -w0 android-release.jks` |
| `ANDROID_KEYSTORE_PASSWORD` | contraseña del keystore |
| `ANDROID_KEY_ALIAS` | `hostmetrics` |
| `ANDROID_KEY_PASSWORD` | contraseña de la clave |

Verifica el resultado:

```bash
$ANDROID_HOME/build-tools/36.0.0/apksigner verify --print-certs \
  android/app/build/outputs/apk/release/app-release.apk
```

El `SHA-256` del certificado de firma es distinto del fingerprint TLS del
agente: el primero autentica el APK, el segundo el certificado del servidor.

## Reproducibilidad

- El `.deb` es reproducible para el mismo binario y `SOURCE_DATE_EPOCH`; CI
  comprueba dos builds con el mismo SHA-256.
- Los binarios musl no son byte a byte reproducibles entre toolchains
  distintas; se publica `SHA256SUMS` y se firma la release desde el tag.
- El APK firmado no es reproducible byte a byte por la firma; `assembleRelease`
  sin firma permite comparar el contenido generado por R8 entre ejecuciones,
  no es una garantía byte a byte de la toolchain.
- AGP 8.13 embarca un R8 que avisa al parsear metadatos de Kotlin 2.4
  (`An error occurred when parsing kotlin metadata`). Es un warning conocido:
  R8 no usa esos metadatos para esta app y el APK resultante arranca y
  deserializa correctamente; se revisará al subir AGP.

## Rollback

1. Borra o marca como pre-release la release afectada en GitHub.
2. Si el problema está en el agente, publica un tag de parche (`v0.1.1`) con el
   `.deb` corregido; no reutilices un tag ya publicado.
3. La app no tiene actualización automática en v1: distribuye el APK nuevo y
   documenta que hay que desinstalar/reinstalar si cambia la firma.
