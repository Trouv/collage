use std::marker::PhantomData;

use bevy::asset::uuid::uuid;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use bevy_asset_loader::prelude::*;
use bevy_pipe_affect::prelude::*;
use bevy_skein::SkeinAppExt;
use bytemuck::NoUninit;

use crate::clear_skies::ClearSkiesState;

/// Plugin that defines and animates entities affected by wind.
pub fn wind_plugin(app: &mut App) {
    app.insert_skein_preset("Branch", BlowsInTheWind::BRANCH)
        .insert_skein_preset("Trunk", BlowsInTheWind::TRUNK)
        .insert_skein_preset("Grass", BlowsInTheWind::GRASS)
        .add_plugins(MaterialPlugin::<BlowsInTheWindMaterial>::default())
        .add_systems(
            OnEnter(ClearSkiesState::Setup),
            CommandSpawn::<Wind>::default.pipe(affect),
        )
        .add_systems(
            Update,
            (
                (
                    wind_behavior.pipe(affect),
                    wind_position.pipe(affect),
                    write_wind_status.pipe(affect),
                )
                    .chain(),
                apply_blows_in_the_wind_material.pipe(affect),
            )
                .run_if(
                    in_state(ClearSkiesState::PaintSkies)
                        .or_else(in_state(ClearSkiesState::PlaySkies)),
                ),
        );
}

/// Component for foliage that "blows in the wind".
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

const WIND_STATUS_BUFFER_HANDLE: Handle<ShaderBuffer> =
    Handle::Uuid(uuid!("819d9d05-93c8-454d-a5cc-1f1ac8d152c4"), PhantomData);

pub type BlowsInTheWindMaterial = ExtendedMaterial<StandardMaterial, BlowsInTheWindExtension>;

#[derive(Clone, PartialEq, Debug, AsBindGroup, Asset, TypePath)]
pub struct BlowsInTheWindExtension {
    #[storage(100, read_only)]
    wind_status: Handle<ShaderBuffer>,
    #[texture(101)]
    wind_noise_texture: Handle<Image>,
    #[uniform(102)]
    flexibility: f32,
}

const BLOWS_IN_THE_WIND_SHADER_PATH: &str = "shaders/blows_in_the_wind.wesl";

impl MaterialExtension for BlowsInTheWindExtension {
    fn vertex_shader() -> ShaderRef {
        BLOWS_IN_THE_WIND_SHADER_PATH.into()
    }
}

#[derive(Clone, PartialEq, Eq, Default, Debug, Resource, AssetCollection)]
pub struct WindAssetCollection {
    #[asset(path = "textures/wind_noise_texture.png")]
    wind_noise_texture: Handle<Image>,
}

fn apply_blows_in_the_wind_material(
    blows_in_the_wind_query: Query<
        (Entity, &BlowsInTheWind, &MeshMaterial3d<StandardMaterial>),
        (With<BlowsInTheWind>, With<MeshMaterial3d<StandardMaterial>>),
    >,
    assets: Res<WindAssetCollection>,
    materials: Res<Assets<StandardMaterial>>,
) -> Vec<
    AssetAddAnd<
        BlowsInTheWindMaterial,
        (
            EntityCommandRemove<MeshMaterial3d<StandardMaterial>>,
            EntityCommandInsert<MeshMaterial3d<BlowsInTheWindMaterial>>,
        ),
    >,
> {
    blows_in_the_wind_query
        .iter()
        .flat_map(|(entity, blows_in_the_wind, base_material)| {
            println!("material added");

            let base = materials.get(base_material)?.clone();

            let extension = BlowsInTheWindExtension {
                wind_status: WIND_STATUS_BUFFER_HANDLE,
                wind_noise_texture: assets.wind_noise_texture.clone(),
                flexibility: blows_in_the_wind.flexibility,
            };

            let material = ExtendedMaterial { base, extension };

            Some(asset_add_and(material, move |handle| {
                (
                    entity_command_remove(entity),
                    entity_command_insert(entity, MeshMaterial3d(handle)),
                )
            }))
        })
        .collect()
}

#[derive(Copy, Clone, PartialEq, Debug, Default, ShaderType, NoUninit)]
#[repr(C)]
struct WindStatus {
    translation: Vec2,
    force: Vec2,
}

#[derive(Copy, Clone, PartialEq, Debug, Default, Reflect, Component)]
#[reflect(Component)]
#[require(Transform)]
struct Wind {
    force: Vec2,
}

fn wind_behavior() -> QueryMap<&'static Wind, ComponentSet<Wind>> {
    query_map(|_: &Wind| {
        component_set(Wind {
            force: Vec2::new(50.0, 10.0),
        })
    })
}

fn wind_position(
    time: Res<Time>,
    wind_query: Single<(Entity, &Wind, &Transform)>,
) -> QueryEntityAffect<ComponentSet<Transform>> {
    let delta_secs = time.delta_secs();
    let (wind_entity, wind, transform) = *wind_query;
    let wind_force = Vec3::new(wind.force.x, 0.0, wind.force.y);
    query_entity_affect(
        wind_entity,
        component_set(transform.with_translation(transform.translation + wind_force * delta_secs)),
    )
}

fn write_wind_status(wind: Single<(&Wind, &Transform)>) -> AssetInsert<ShaderBuffer> {
    let (wind, transform) = *wind;
    let wind_status = WindStatus {
        translation: transform.translation.xz(),
        force: wind.force,
    };
    let shader_buffer = ShaderBuffer::from(vec![wind_status]);

    asset_insert(&WIND_STATUS_BUFFER_HANDLE, shader_buffer)
}
