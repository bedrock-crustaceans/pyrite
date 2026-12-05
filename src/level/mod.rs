use crate::level::generator::nether::NetherGenerator;
use crate::level::generator::overworld::OverworldGenerator;
use crate::level::generator::seed::parse_seed;
use bevy_app::{App, Plugin};
use chorus::core::schedule::Budget;
use chorus::level::dimension_type::DimensionType;
use chorus::level::generator::dimension::Dimension;
use chorus::level::generators::{AppGeneratorExt, SpawnStep};

pub mod generator;

pub struct BetaGeneratorsPlugin;

impl Plugin for BetaGeneratorsPlugin {
    fn build(&self, app: &mut App) {
        app.set_seed_parser(parse_seed)
            .set_generator(DimensionType::Overworld, |ctx| OverworldGenerator::new(ctx.seed, ctx.blocks))
            .set_generator(DimensionType::Nether, |ctx| NetherGenerator::new(ctx.seed, ctx.blocks))
            .set_spawn_finder(DimensionType::Overworld, |ctx| {
                let spawn = OverworldGenerator::new(ctx.seed, ctx.blocks).find_spawn();
                move |_: &mut Dimension, _: Budget| SpawnStep::Found(spawn)
            });
    }
}
