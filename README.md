# Hostmetrics

Agente headless en Rust que expone métricas de un host Linux a una app Android
Kotlin/Compose mediante HTTPS con pairing y tokens.

**Estado:** M0 completado (2026-12-08). Siguiente: M1 (sampler, colectores base y API mínima).

- Plan completo: [ROADMAP.md](ROADMAP.md)
- Decisiones: [docs/decisions](docs/decisions)
- API: pendiente de M2

## Comandos

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo deny check
cargo audit
```

## Licencia

MIT OR Apache-2.0. No contiene código de GNOME Resources; solo se usa como
referencia de UX.
