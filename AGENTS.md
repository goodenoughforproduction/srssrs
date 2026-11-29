# AGENTS.md

Placeholders: `<x:snake_case>` is snake_case, `<x:camel_case>` is CamelCase.

## General

- Never use the `mod.rs` pattern. Declare submodules in a sibling file (`foo.rs` next to `foo/`).

## Domain crate (`crates/domain`)

### Value objects

- Path: `crates/domain/src/value_objects/<value_object_name:snake_case>.rs`

### Entities

- Path: `crates/domain/src/entities/<entity_name:snake_case>.rs`
- Every entity requires a value object enum `<entity_name:camel_case>FilterStrategy` with a single variant `All`.
- `<entity_name:camel_case>FilterStrategy` implements `Display`, so it can be used in the error text below.

### Entity repository ports

- Path: `crates/domain/src/traits/repositories/query/research_<entity_name:snake_case>.rs`
- Trait: `Research<entity_name:camel_case>`
  - Async, using `async_trait`, and `Send + Sync`.
  - One function: `async fn research_<entity_name:snake_case>(&self, filter_strategy: <entity_name:camel_case>FilterStrategy)`
  - Returns `Result<Vec<<entity_name:camel_case>>, Research<entity_name:camel_case>Error>`
- Error: `Research<entity_name:camel_case>Error`
  - Declared in the same file as the trait, using the `thiserror` crate.
  - Single variant: `CouldNotRetrieveWithStrategy(<entity_name:camel_case>FilterStrategy, String)`
  - Error text: `"could not retrieve with strategy: {0} {1}"`

## Application crate (`crates/application`)

### Use case ports

- Path: `crates/application/traits/use_cases/<usecase_name:snake_case>_execute.rs`
- Trait: `<usecase_name:camel_case>UseCase`
  - Async, using `async_trait`, and `Send + Sync`.
  - One function: `execute` with a single argument, the struct `<usecase_name:camel_case>InputDTO`.
  - Returns `Result<<usecase_name:camel_case>OutputDTO, <usecase_name:camel_case>Error>`
- `<usecase_name:camel_case>OutputDTO`: struct.
- `<usecase_name:camel_case>Error`
  - Enum using the `thiserror` crate.
  - Single variant: `CouldNotExecute(String)`
  - Error text: `"could not execute use case: {0}"`
