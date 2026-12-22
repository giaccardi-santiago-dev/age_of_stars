use bevy::prelude::*;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Deterministic network-safe ID used instead of raw Bevy Entity handles.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NetId(pub u64);

/// Identifies which player owns an entity (avoids global player singletons).
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnerPlayer(pub u32);

/// Persistent AI goal so units never stand idle when zooming out to System Overview.
#[derive(Component, Serialize, Deserialize, Clone, Debug)]
pub enum StandingOrder {
    MoveTo { destination: Vec3 },
    EngageTarget { target: NetId, preferred_range: f32 },
    Escort { anchor: NetId, offset: Vec3 },
    HoldPosition,
}

#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug)]
pub enum CombatStance {
    Aggressive,
    Defensive,
    Evasive,
}

/// Every player click or UI action serializes into a PlayerCommand first.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum PlayerCommand {
    IssueFleetOrder {
        player_id: u32,
        ship_id: NetId,
        order: StandingOrder,
    },
    QueueBuilding {
        player_id: u32,
        planet_id: NetId,
        tile: (u8, u8),
        building_id: String,
    },
    ToggleFirstPersonSurge {
        player_id: u32,
        active: bool,
    },
}

#[derive(Resource, Default)]
pub struct CommandQueue {
    pub pending: Vec<PlayerCommand>,
}

#[derive(Resource, Default)]
pub struct NetIdMap {
    pub entities: HashMap<NetId, Entity>,
}

#[derive(Resource)]
pub struct GalaxyRng(pub ChaCha8Rng);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Age of Stars — Alpha".into(),
                ..default()
            }),
            ..default()
        }))
        .init_resource::<CommandQueue>()
        .init_resource::<NetIdMap>()
        .insert_resource(GalaxyRng(ChaCha8Rng::seed_from_u64(42)))
        .add_systems(Startup, setup_camera)
        .add_systems(FixedUpdate, process_player_commands)
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 25.0, 35.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn process_player_commands(
    mut queue: ResMut<CommandQueue>,
    net_map: Res<NetIdMap>,
    mut orders: Query<(&OwnerPlayer, &mut StandingOrder)>,
) {
    for cmd in queue.pending.drain(..) {
        if let PlayerCommand::IssueFleetOrder {
            player_id,
            ship_id,
            order,
        } = cmd
        {
            if let Some(&entity) = net_map.entities.get(&ship_id) {
                if let Ok((owner, mut current_order)) = orders.get_mut(entity) {
                    if owner.0 == player_id {
                        *current_order = order;
                    }
                }
            }
        }
    }
}
