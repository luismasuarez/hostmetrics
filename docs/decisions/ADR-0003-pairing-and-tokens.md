# ADR-0003: Pairing por HMAC y tokens opacos

- **Estado:** aceptado
- **Fecha:** 2026-12-09

## Contexto

El agente se controla desde una app Android en LAN o VPN. El pairing debe ser
fácil de teclear, resistente a fuerza bruta y no debe dejar credenciales
reutilizables en la base de datos. El modo v1 es de solo lectura.

## Decisión

**Pairing**

- Código de 48 bits (12 caracteres hexadecimales), mostrado como
  `XXXX-XXXX-XXXX`.
- TTL de 5 minutos, un solo uso y 5 intentos totales.
- Solo se guarda `HMAC-SHA256(code)` con una clave de 32 bytes en `meta`.
- Un intento inválido consume un intento; el código se borra al canjearse.
- El endpoint `/api/v1/pair` limita a 5 peticiones/minuto por IP.

**Tokens**

- 32 bytes aleatorios, devueltos una sola vez como 64 caracteres hexadecimales.
- En reposo solo se guarda `SHA-256(token)`; el token no se puede reconstruir.
- Scopes: `read` en v1; `control` reservado.
- Verificación por búsqueda directa del digest, sin recorrer la tabla.
- Revocación por dispositivo: el chequeo de dispositivo revocado invalida
  todos sus tokens.
- Los campos `expires_at` y `revoked_at` existen desde M1; la rotación y la
  expiración configurable se exponen en M2.

## Consecuencias

- Una copia de la base de datos no permite autenticarse.
- La revocación es inmediata y local.
- El agente no necesita JWT ni claves de firma de sesión.
- Un código de 48 bits es suficiente porque la ventana es de 5 minutos, hay
  cinco intentos y el rate limit es por IP.
- Restaurar una copia antigua de la base de datos puede reactivar un
  dispositivo revocado; la operación debe documentarse.

## Alternativas descartadas

- Guardar el código o el token en claro: expone credenciales ante una fuga.
- JWT: firma, rotación y claims innecesarios para un único emisor.
- Códigos de 6 dígitos: 20 bits, insuficientes incluso con rate limit.
- mTLS: fricción de despliegue y pinning de certificados de cliente.
