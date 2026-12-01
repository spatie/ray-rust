# Changelog

All notable changes to `spatie-ray` will be documented in this file.

## 1.0.3 - 2026-12-01

- Republish the 2.0.0 implementation on the 1.x patch line. Version 2.0.0 is superseded.

- HTML-escape image locations instead of removing quotes, preserving URL query parameters and attribute contents.
- Replace string-based `Error::Config` and `Error::Xml` causes with `ConfigError` and `XmlError`. XML errors retain their source chain.
- Return `Error::InvalidTable` for scalar table input instead of a configuration error.
- Split measurement and request handling into focused modules and avoid intermediate payload clones.
- Enforce selected Clippy lints and clarify the configuration and usage guides.

## 1.0.2 - 2026-11-30

- Update dependencies to their latest stable versions.
- Adapt XML whitespace handling to quick-xml 0.42.

## 1.0.1 - 2026-11-24

- Focus the guides on Rust values, Ray configuration and runtime behavior.

## 1.0.0 - 2026-11-24

- Initial Rust client for Ray's HTTP protocol, with caller-aware macros, fluent entries, structured output, app controls, counters, timers, limits and pause/continue support.
- Executable guides and captured PHP protocol compatibility checks.
