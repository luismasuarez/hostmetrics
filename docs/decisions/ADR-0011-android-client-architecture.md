# ADR-0011: Cliente Android con una actividad, un ViewModel y navegación por estado

- **Estado:** aceptado
- **Fecha:** 2026-12-09

## Contexto

La app Android consume el contrato `/api/v1` de un único host: siete pantallas
de solo lectura, pairing manual o por QR, SSE con polling de respaldo y un
token que debe vivir cifrado. El equipo es pequeño y la app tiene que poder
probarse sin emulador ni infraestructura de DI.

## Decisión

- **Una sola `MainActivity`** con Jetpack Compose y **un único
  `HostmetricsViewModel`** que expone un `StateFlow<HostmetricsUiState>`.
- **Navegación por estado** con un `enum Screen`; no se usa Navigation
  Compose. Las pantallas de detalle llevan su propio estado (PID o interfaz
  seleccionada) dentro del mismo `UiState`, de modo que el back del sistema
  vuelve a la pantalla anterior sin grafo de navegación.
- **`MetricsSource` como puerto**: la UI depende de una interfaz, no de
  OkHttp. `MetricsRepository` implementa el puerto real y los tests usan un
  fake en memoria; no hay framework de inyección de dependencias, el
  `AppContainer` compone el grafo a mano.
- **SSE como fuente principal** (`/api/v1/events`) con un `SseParser` propio
  sobre OkHttp. Si el stream se corta, el ViewModel activa polling cada 2 s y
  reintenta SSE cada 10 s; al recuperar el stream cancela el polling. La
  cabecera muestra `SSE LIVE` o `LIVE · 2 S`.
- **Pairing explícito**: el fingerprint se fija con un `X509TrustManager`
  propio antes de guardar token; el token se cifra con AES-GCM y una clave
  no exportable de Android Keystore.
- **DTOs con `kotlinx.serialization`** y `ignoreUnknownKeys` para tolerar
  campos aditivos del agente.

## Consecuencias

- El estado es inspeccionable y testeable en JVM sin instrumentación: 19
  tests unitarios cubren DTOs, parser SSE, fingerprint, QR, formato y el
  ViewModel.
- Cambiar de host o rotar token reconstruye el `OkHttpClient` pineado; el
  cliente anterior se apaga sin hacer I/O de red en el hilo principal
  (`dispatcher.executorService.shutdown()`, sin `evictAll()`), lo que evita
  `NetworkOnMainThreadException` con StrictMode.
- La navegación por estado obliga a añadir a mano cada pantalla al `enum` y a
  resolver el back; a cambio, no hay dependencia ni grafo que mantener.
- La app es de un solo host y de solo lectura; no hay multi-host ni acciones
  de control.

## Alternativas descartadas

- **Navigation Compose**: útil con deep links y muchos destinos; aquí añade
  configuración y estado serializable sin resolver un problema real.
- **Varias actividades/fragmentos**: más ciclo de vida y `Intent` que
  mantener para siete pantallas.
- **Hilt/Koin**: el grafo son cuatro objetos creados en `AppContainer`; un
  framework de DI sería complejidad sin beneficio.
- **Retrofit + converter**: OkHttp y `kotlinx.serialization` ya bastan; se
  evita otra capa de anotaciones.
- **WebView sobre una UI web**: rompe Keystore/pinning nativo y el diseño
  Compose acordado.
