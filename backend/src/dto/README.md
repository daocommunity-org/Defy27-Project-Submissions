# DTOs (`src/dto/`)

Versioned Data Transfer Objects (request and response structs).

## Subfolders

- [`v1/`](./v1/README.md) — API v1 request/response DTOs.

## Conventions

- Serialize responses with `#[serde(rename_all = "camelCase")]`.
- Deserialize write payloads with `#[serde(deny_unknown_fields)]` and `#[derive(validator::Validate)]` so `ValidatedJson<T>` enforces both strict schemas (`400`) and semantic rules (`422`).
