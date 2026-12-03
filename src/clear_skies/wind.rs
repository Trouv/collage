use bevy::prelude::*;
use bevy_pipe_affect::prelude::*;
use bevy_skein::SkeinAppExt;

pub fn wind_plugin(app: &mut App) {
    app.insert_skein_preset("Branch", BlowsInTheWind::BRANCH);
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
