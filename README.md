# App Store

App Store is a SigmaOS component providing a functional domain model for `app-store2` with validated state, deterministic storage, and typed errors.

## Description

App Store app store compatibility layer for SigmaOS

## Domain model

- `AppStore` — domain entity

## API

- `new()`

## Testing

```sh
cargo test
```

Tests are deterministic, isolated, and self-validating.
