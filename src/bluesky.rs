use bevy::prelude::*;

use crate::GameState;
use crate::scene::{LoopLayer, Player, spawn_looping_layer};
use crate::scroll::Scrollable;
use crate::transition::SceneExit;

pub struct BlueSkyPlugin;

impl Plugin for BlueSkyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::BlueSky), setup);
    }
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    let state = GameState::BlueSky;

    // 青空
    spawn_looping_layer(
        &mut commands,
        &asset_server,
        state,
        LoopLayer {
            image: "img/back/bluesky_pix.png",
            src_width: 256.0,
            scale: 4.5,
            y: 0.0,
            z: 0.0,
            speed: 40.0,
        },
    );
    // 草原
    spawn_looping_layer(
        &mut commands,
        &asset_server,
        state,
        LoopLayer {
            image: "img/back/grass.png",
            src_width: 256.0,
            scale: 6.0,
            y: -180.0,
            z: 5.0,
            speed: 350.0,
        },
    );

    // 自転車
    commands.spawn((
        Sprite::from_image(asset_server.load("img/chara/bycycle.png")),
        Transform::from_xyz(0.0, 0.0, 7.0).with_scale(Vec3::splat(3.0)),
        Player,
        DespawnOnExit(state),
    ));

    // 木（手前は速く大きく、奥はゆっくり小さく）
    let trees = [
        (Vec3::new(300.0, 60.0, 10.0), 10.0, 350.0),
        (Vec3::new(-300.0, 60.0, 10.0), 10.0, 350.0),
        (Vec3::new(500.0, 60.0, 3.0), 8.0, 120.0),
        (Vec3::new(100.0, 60.0, 3.0), 8.0, 120.0),
    ];
    for (pos, scale, speed) in trees {
        commands.spawn((
            Sprite::from_image(asset_server.load("img/object/tree_pixel.png")),
            Transform::from_translation(pos).with_scale(Vec3::splat(scale)),
            Scrollable { speed, wrap: 700.0 },
            DespawnOnExit(state),
        ));
    }

    // 締め: 2000px 進んだら大きな木で画面を覆って海へ
    commands.insert_resource(SceneExit {
        goal: 2000.0,
        speed: 350.0,
        cover_image: "img/object/tree_pixel.png",
        cover_src_width: 32.0,
        cover_scale: 40.0,
        cover_y: 0.0,
        cover_speed: 1000.0,
        next: GameState::Sea,
        ..default()
    });
}
