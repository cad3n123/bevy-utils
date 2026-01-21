use bevy::{
    app::{Plugin, Update},
    ecs::{
        component::ComponentInfo,
        entity::Entity,
        message::{Message, MessageReader},
        world::World,
    },
};

pub struct DebugPlugin;
impl Plugin for DebugPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_message::<PrintEntityInfo>();

        app.add_systems(Update, PrintEntityInfo::system);
    }
}

#[derive(Message)]
struct PrintEntityInfo(Entity);

impl PrintEntityInfo {
    fn system(mut messages: MessageReader<PrintEntityInfo>, world: &World) {
        for message in messages.read() {
            if let Ok(components) = world.inspect_entity(message.0) {
                println!(
                    "{:#?}",
                    components.map(ComponentInfo::name).collect::<Vec<_>>()
                );
            }
        }
    }
}
