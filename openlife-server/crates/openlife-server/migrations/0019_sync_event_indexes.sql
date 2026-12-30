-- Push looks up who wrote each version of an entity and whether a mutation was already applied.
CREATE INDEX ix_sync_events_entity
    ON sync_events (user_id, entity_type, entity_client_id, entity_version);

CREATE INDEX ix_sync_events_mutation
    ON sync_events (user_id, mutation_id)
    WHERE mutation_id <> '';
