use std::marker::PhantomData;

use bevy::ecs::{component::Component, entity::Entity};

#[derive(Component)]
#[relationship(relationship_target = ContainerEntities<C>)]
pub struct Container<C: Component> {
    #[relationship]
    parent: Entity,
    _phantom: PhantomData<C>,
}

#[derive(Component)]
#[relationship_target(relationship = Container<C>, linked_spawn)]
pub struct ContainerEntities<C: Component> {
    #[relationship]
    children: Vec<Entity>,
    _phantom: PhantomData<C>,
}
