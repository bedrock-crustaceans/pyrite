use bevy_app::{App, Startup};
use bevy_ecs::prelude::IntoScheduleConfigs;
use chorus::DefaultPlugins;
use chorus::registry::StartupStage;
use pyrite::level::override_level;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, override_level.in_set(StartupStage::Dimensions))
        .run();
}
