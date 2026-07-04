use bevy::prelude::*;

// main.rs で定義した共有の型を借りてくる（crate = このクレートのルート = main.rs）
use crate::GameState;

pub struct BlueSkyPlugin;

/// Back BlueSky
#[derive(Component)]
struct BackBlueSky;

#[derive(Component)]
struct GrassField;

/// player
#[derive(Component)]
struct Player;

/// Tree
#[derive(Component)]
struct Tree;

/// スクロールする物すべてに付ける目印。速さ(speed)を各自が持つ
#[derive(Component)]
struct Scrollable {
    speed: f32,
}

impl Plugin for BlueSkyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::BlueSky), spawn_bluesky)
            .add_systems(Update, scroll_objects.run_if(in_state(GameState::BlueSky)));
    }
}

fn spawn_bluesky(mut commands: Commands, asset_server: Res<AssetServer>) {
    //青空
    commands.spawn((
        Sprite::from_image(asset_server.load("img/back/back_bluesky.png")),
        Transform::from_xyz(0.0, 0.0, 0.0),
        BackBlueSky,
        DespawnOnExit(GameState::BlueSky),
    ));

    //草原
    commands.spawn((
        Sprite::from_image(asset_server.load("img/back/grass_field.png")),
        Transform::from_xyz(0.0, -180.0, 5.0),
        GrassField,
        DespawnOnExit(GameState::BlueSky),
    ));

    // プレイヤー
    commands.spawn((
        Sprite::from_image(asset_server.load("img/chara/player.png")),
        Transform::from_xyz(0.0, -10.0, 7.0),
        Player,
        DespawnOnExit(GameState::BlueSky),
    ));

    // 木
    //(x,y,z,scale,speed)
    let trees = [
        (300.0, 90.0, 10.0, 1.5, 350.0),
        (-300.0, 90.0, 10.0, 1.5, 350.0),
        (500.0, 60.0, 3.0, 1.2, 120.0),
        (100.0, 60.0, 3.0, 1.2, 120.0),
    ];

    for (x, y, z, scale, speed) in trees {
        commands.spawn((
            Sprite::from_image(asset_server.load("img/object/tree.png")),
            Transform::from_xyz(x, y, z).with_scale(Vec3::splat(scale)),
            Tree,
            Scrollable { speed },
            DespawnOnExit(GameState::BlueSky),
        ));
    }
}

fn scroll_objects(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<(&mut Transform, &Scrollable)>,
) {
    let mut dir = 0.0;
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        dir += 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        dir -= 1.0;
    }

    for (mut transform, scrollable) in &mut query {
        transform.translation.x += dir * scrollable.speed * time.delta_secs();

        if transform.translation.x < -700.0 {
            transform.translation.x = 700.0;
        }
    }
}
