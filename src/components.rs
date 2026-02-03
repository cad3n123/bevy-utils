use std::marker::PhantomData;

use bevy::ecs::{component::Component, entity::Entity};

#[derive(Component, Clone)]
#[relationship(relationship_target = ContainerEntities<C>)]
pub struct Container<C: Send + Sync + 'static> {
    #[relationship]
    container: Entity,
    _phantom: PhantomData<C>,
}

#[derive(Component, Default)]
#[relationship_target(relationship = Container<C>, linked_spawn)]
pub struct ContainerEntities<C: Send + Sync + 'static> {
    #[relationship]
    entities: Vec<Entity>,
    _phantom: PhantomData<C>,
}
