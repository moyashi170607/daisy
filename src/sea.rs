use bevy::prelude::*;

use crate::GameState;
use crate::scene::{LoopLayer, Player, spawn_looping_layer};
use crate::scroll::{AutoScroll, Scrollable};
use crate::transition::SceneExit;

pub struct SeaPlugin;

impl Plugin for SeaPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Sea), setup);
    }
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    let state = GameState::Sea;

    // 空
    spawn_looping_layer(
        &mut commands,
        &asset_server,
        state,
        LoopLayer {
            image: "img/back/sea_sky.png",
            src_width: 256.0,
            scale: 4.5,
            y: 0.0,
            z: 0.0,
            speed: 40.0,
        },
    );
    // 海面
    spawn_looping_layer(
        &mut commands,
        &asset_server,
        state,
        LoopLayer {
            image: "img/back/sea_ground.png",
            src_width: 256.0,
            scale: 6.0,
            y: -180.0,
            z: 5.0,
            speed: 350.0,
        },
    );

    // 自転車
    commands.spawn((
        Sprite::from_image(asset_server.load("img/chara/bycycle_sea.png")),
        Transform::from_xyz(0.0, 50.0, 7.0).with_scale(Vec3::splat(2.5)),
        Player,
        DespawnOnExit(state),
    ));

    commands.spawn((
        Sprite::from_image(asset_server.load("img/object/sea.png")),
        Transform::from_xyz(0.0, -350.0, 9.0).with_scale(Vec3::splat(6.0)),
        Player,
        DespawnOnExit(state),
    ));

    // 消波ブロック
    for i in -4..=4 {
        commands.spawn((
            Sprite::from_image(asset_server.load("img/object/wave_dissipatio_block.png")),
            Transform::from_xyz(i as f32 * 200.0, -250.0, 7.0).with_scale(Vec3::splat(4.0)),
            Scrollable {
                speed: 120.0,
                wrap: 700.0,
            },
            DespawnOnExit(state),
        ));
    }

    // 波
    for i in 0..=1 {
        commands.spawn((
            Sprite::from_image(asset_server.load("img/object/wave2.png")),
            Transform::from_xyz(i as f32 * 500.0, -200.0, 10.0).with_scale(Vec3::splat(8.0)),
            AutoScroll {
                speed: -120.0,
                wrap: 700.0,
            },
            DespawnOnExit(state),
        ));
    }

    // 締め: 2000px 進んだら草原へ戻る
    commands.insert_resource(SceneExit {
        goal: 2000.0,
        speed: 350.0,
        cover_image: "img/object/wave.png",
        cover_src_width: 64.0,
        cover_scale: 40.0,
        cover_y: 0.0,
        cover_speed: 1000.0,
        next: GameState::BlueSky,
        ..default()
    });
}
