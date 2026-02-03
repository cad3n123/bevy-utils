use bevy::ecs::{
    entity::Entity,
    query::QueryFilter,
    system::{Commands, Query},
};

pub fn cleanup_system<F: QueryFilter>(mut commands: Commands, query: Query<Entity, F>) {
    for e in &query {
        commands.entity(e).despawn();
    }
}
