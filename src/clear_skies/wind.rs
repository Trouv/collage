use bevy::prelude::*;
use bevy_skein::SkeinAppExt;

pub fn wind_plugin(app: &mut App) {
    app.insert_skein_preset("Branch", BlowsInTheWind::BRANCH)
        .insert_skein_preset("Trunk", BlowsInTheWind::TRUNK)
        .insert_skein_preset("Grass", BlowsInTheWind::GRASS);
}

#[derive(Copy, Clone, PartialEq, Default, Debug, Reflect, Component)]
#[reflect(Component)]
pub struct BlowsInTheWind {
    flexibility: f32,
}

impl BlowsInTheWind {
    const BRANCH: Self = BlowsInTheWind { flexibility: 1.0 };
    const TRUNK: Self = BlowsInTheWind { flexibility: 0.1 };
    const GRASS: Self = BlowsInTheWind { flexibility: 1.0 };
}
