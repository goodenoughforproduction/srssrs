never use mod.rs pattern
value objects are created at crates/domain/src/value_objects/<value_object_name:snake_case>.rs
entities are created at crates/domain/src/entities/<entity_name:snake_case>.rs
    every entity created requires new value object enum named <entity_name:camel_case>FilterStrategy with single attribute All
entity repository ports are created at crates/domain/src/traits/repositories/query/research_<entity_name:snake_case>.rs using snake case
    they are always async using async_trait create and send and sync
    async fn research_<entity_name:snake_case> with single enum argument <entity_name:camel_case>FilterStrategy
    the trait is named Research<entity_name:camel_case> and returns Result<Vec<<entity_name:camel_case>>, Research<entity_name:camel_case>Error>
    Research<entity_name:camel_case>Error is an enum using the thiserror crate, declared in the same file as the trait, with single attribute CouldNotRetrieveWithStrategy(<entity_name:camel_case>FilterStrategy, String) and error text "could not retrieve with strategy: {0} {1}"
    <entity_name:camel_case>FilterStrategy implements Display so it can be used in the error text
