use bevy_app::App;
use chorus::DefaultPlugins;
use pyrite::level::BetaGeneratorsPlugin;

fn main() {
    App::new().add_plugins(DefaultPlugins).add_plugins(BetaGeneratorsPlugin).run();
}
