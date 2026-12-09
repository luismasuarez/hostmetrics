# App Android

Cliente Android de Hostmetrics: Kotlin + Jetpack Compose, read-only, contra el
contrato `/api/v1` del agente Linux.

## Estado

M4 implementa el vertical slice de la app:

- Pairing manual y por QR con fingerprint SHA-256.
- Token Bearer cifrado en Android Keystore.
- Dashboard de resumen con CPU, memoria, GPU, batería, discos y red.
- Recursos: CPU y núcleos, memoria/swap, GPU, discos, red, batería y sensores.
- Apps agrupadas y procesos con búsqueda, orden y detalle.
- Detalle de proceso y de interfaz de red.
- Sensores y temperaturas.
- Host y conexión: URL, fingerprint, token, colectores, privacidad, rotación y
  borrado local.
- SSE `/api/v1/events` con fallback automático a polling cada 2 s.
- Manejo de `[]`, `null`, colectores `degraded/disabled`, 401/403/429/503 y
  RFC 9457 con `request_id`.

## Módulo y arquitectura

```
android/app/src/main/java/dev/hostmetrics/app/
├─ AppContainer.kt              composition root
├─ HostmetricsApplication.kt
├─ MainActivity.kt
├─ data/
│  ├─ MetricsRepository.kt      cliente autenticado + stores
│  ├─ model/                    DTOs del contrato v1
│  └─ store/                    settings y token cifrado
├─ net/                         OkHttp, pairing, pinning, SSE
├─ security/                    fingerprint y QR
└─ ui/                          estado, shell, pantallas, tema e iconos
```

- Una sola `MainActivity` y un `HostmetricsViewModel` con `StateFlow`.
- Navegación por estado (`Screen`), sin librería de navegación.
- `MetricsSource` separa la UI del transporte y permite tests con un fake.
- `MetricsRepository` posee el `OkHttpClient` pineado y lo reemplaza al cambiar
  de host o rotar token.
- DTOs `@Serializable` con `ignoreUnknownKeys`, `explicitNulls = false` y
  `coerceInputValues = true`; los campos desconocidos del agente no rompen la
  app.

## Pairing y seguridad

- El agente imprime un QR por defecto (`hostmetrics pair` o `sudo
  hostmetrics onboard`) con el payload
  `{v, url, fingerprint_sha256, code}`. La app lo escanea y rellena URL,
  fingerprint y código sin teclearlos.
- `POST /api/v1/pair` con `code` y `device_name`.
- La app fija el SHA-256 del certificado con un `X509TrustManager` propio. No
  usa el trust store del sistema para el agente y no acepta otro certificado.
- El token se guarda con AES-GCM; la clave AES-256 vive en Android Keystore y
  no es exportable. En preferencias solo queda IV + ciphertext.
- `allowBackup=false`, reglas de extracción que excluyen preferencias y
  `cleartextTrafficPermitted=false`.
- El token nunca se muestra en la UI ni se escribe en logs.
- Rotación: `POST /api/v1/devices/rotate`; el token nuevo sustituye al anterior
  en Keystore.
- Olvidar host borra token, URL y fingerprint.

## SSE y polling

`/api/v1/events` es la fuente principal. Cada evento `snapshot` actualiza el
estado y el histórico de CPU/memoria. Si el stream se corta, la app:

1. Activa polling cada 2 s.
2. Reintenta SSE cada 10 s.
3. Vuelve a SSE y cancela el polling cuando el stream se recupera.

La cabecera muestra `SSE LIVE` o `LIVE · 2 S` según el modo. `/ready` se
consulta en cada refresco y se muestra en Sensores.

## Diseño

- Fuente visual: `DESIGN.md` (Obsidian Dashboard) y los HTML de
  `docs/stitch_mobile_app_screen_design/`.
- Tema oscuro único: `#0B0C10` de fondo, `#12131A` de superficie, borde
  `#232530`, acento `#6345FF`.
- Tipografía del sistema como fallback de Inter/Plus Jakarta Sans.
- Cards de 12 dp, botones de 8 dp, badges pill, targets de 44 dp y foco visible.
- Sidebar de 260 dp en pantallas anchas; drawer en móvil.
- Iconos Tabler 3.56.0 vendorizados como `ImageVector`; ver
  `THIRD_PARTY_NOTICES.md`.

### Variaciones respecto a los prototipos

Los HTML son una aproximación y la implementación Android varía en estos
puntos, de forma deliberada:

- Es una app nativa Compose, no un dashboard web.
- El código de pairing se introduce como 12 caracteres hex; se normaliza a
  `XXXX-XXXX-XXXX` al emparejar para evitar saltos de cursor.
- El buscador global solo aparece en pantallas anchas; en móvil está dentro de
  Apps y procesos.
- Los charts y gauges son `Canvas` de Compose, sin librería de gráficos.
- No hay pantalla de “marketing banner”; ese bloque del diseño es web.
- El icono de lanzador es un vector propio, no un asset del prototipo.

## Build y tests

```bash
cd android
./gradlew testDebugUnitTest
./gradlew assembleDebug
```

APK: `android/app/build/outputs/apk/debug/app-debug.apk`.

Instalación en un dispositivo conectado:

```bash
adb install -r android/app/build/outputs/apk/debug/app-debug.apk
adb shell am start -n dev.hostmetrics.app/.MainActivity
```

Requisitos: JDK 17, Android SDK 36 y Gradle wrapper 8.13.

### Release

```bash
cd android
./gradlew assembleRelease   # APK firmado o unsigned si no hay keystore
./gradlew bundleRelease     # AAB
```

La firma se lee de `~/.config/hostmetrics/android-release.properties` o del
archivo que indique `HOSTMETRICS_KEYSTORE_PROPERTIES`. Sin ese archivo, el
resultado es `app-release-unsigned.apk`. R8 está activo con
`proguard-rules.pro`; el proceso completo de firma, secretos de CI y
publicación está en [docs/release.md](release.md).

## Probar contra un agente real

```bash
# En el host Linux, con IP de LAN accesible desde el móvil:
hostmetrics --config /tmp/hostmetrics-android/config.toml init \
  --data-dir /tmp/hostmetrics-android/data --lan --port 7879
hostmetrics --config /tmp/hostmetrics-android/config.toml run
hostmetrics --config /tmp/hostmetrics-android/config.toml pair
```

En la app: escanea el QR que imprime `pair` y el pairing queda hecho. Si usas
entrada manual, la URL es `https://<ip-lan>:7879`, el fingerprint lo imprime
`init`/`pair` y el código se escribe como 12 caracteres hex. `Probar TLS`
valida el certificado antes de vincular.

## Validación

- `./gradlew testDebugUnitTest`: **19 tests, 0 fallos** (DTOs, SSE, fingerprint,
  QR, formato y ViewModel).
- `./gradlew assembleDebug`: APK de debug compilado.
- `./gradlew assembleRelease`: APK de release con R8 y recursos reducidos
  (~1,7 MB frente a ~12 MB de debug), firmado si existe
  `~/.config/hostmetrics/android-release.properties` o
  `HOSTMETRICS_KEYSTORE_PROPERTIES`.
- `apksigner verify --print-certs`: firma v2 válida con el certificado
  `CN=Hostmetrics`.
- Prueba en dispositivo real (Samsung A54, SM-A546E, Android 17): instalación
  del APK de release, arranque, pairing manual con `Probar TLS`,
  deserialización con R8 activo, SSE con datos reales, navegación por resumen,
  recursos, apps/procesos, detalle, red, sensores y host, búsqueda de procesos
  y rotación de token.
- La rotación de token se probó tras corregir el cierre del pool TLS: el
  cliente se reconstruye con el token nuevo, la UI conserva `SSE LIVE`, el
  snapshot sigue avanzando y no hay `NetworkOnMainThreadException` ni
  violaciones de `StrictMode`. El agente registra `token_rotated` en su audit
  JSONL.

## Límites

- Solo Android 8.0+ (`minSdk 26`).
- SSE en primer plano; Android Doze puede suspenderlo y se cae a polling.
- Sin historial persistente: el gráfico vive en memoria y se reinicia con la
  app.
- Sin notificaciones, widgets, foreground service ni WorkManager en M4.
- Sin control de procesos: la app es read-only.
- El certificado autofirmado obliga a re-pair si cambia el fingerprint.
- Los procesos de otros usuarios pueden llegar sin cmdline/usuario por la
  política de privacidad y los permisos del agente.
