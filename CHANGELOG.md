# Changelog

Todas las cambios relevantes se documentan aquí. El formato sigue
[Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Workspace Rust con `hostmetrics-model`, `hostmetrics-plugin-api`,
  `hostmetrics-test-support` y stubs de los crates restantes.
- Modelo puro de snapshots, métricas, procesos, apps y capacidades.
- SPI de colectores con `Collector`, `CollectorMetadata` y `SnapshotBuilder`.
- CI de GitHub Actions, `cargo-deny`, `cargo-audit` y ADR-0001.
- Gates M0 verdes: `fmt`, `clippy -D warnings`, `test`, `deny` y `audit`.
