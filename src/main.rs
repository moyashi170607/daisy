use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "bycycle".into(),
                resolution: (1152, 648).into(), // 幅, 高さ（論理ピクセル）
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(Update, move_player) // 毎フレーム player を動かす
        .run();
}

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

/// ゲーム開始時
fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // 2D カメラを配置（これが無いと何も映らない）
    commands.spawn(Camera2d);

    // 画像を読み込んで表示（z が大きいほど手前）
    commands.spawn((
        Sprite::from_image(asset_server.load("img/back/back_bluesky.png")),
        Transform::from_xyz(0.0, 0.0, 0.0), // 背景：一番奥
        BackBlueSky,
    ));

    commands.spawn((
        Sprite::from_image(asset_server.load("img/back/grass_field.png")),
        Transform::from_xyz(0.0, -180.0, 5.0),
        GrassField,
    ));

    commands.spawn((
        Sprite::from_image(asset_server.load("img/chara/player.png")),
        Transform::from_xyz(0.0, -10.0, 7.0), // プレイヤー：背景より手前
        Player,                               // ← 目印を付ける
    ));
    commands.spawn((
        Sprite::from_image(asset_server.load("img/object/tree.png")),
        Transform::from_xyz(300.0, 90.0, 10.0) // 木：一番手前・右に少しずらす
            .with_scale(Vec3::splat(1.5)),
        Tree,
    ));
}

fn move_player(
    keys: Res<ButtonInput<KeyCode>>,              // キー入力
    time: Res<Time>,                              // 経過時間（フレーム差分）
    mut query: Query<&mut Transform, With<Tree>>, // Player 目印付きの Transform だけ取得
) {
    let speed = 300.0;

    for mut transform in &mut query {
        let mut dir = Vec2::ZERO;
        if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
            dir.x += 1.0;
        }
        if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
            dir.x -= 1.0;
        }

        // 斜め移動が速くならないように正規化してから移動
        let delta = dir.normalize_or_zero() * speed * time.delta_secs();
        transform.translation.x += delta.x;
        transform.translation.y += delta.y;

        let pos_x = transform.translation.x;

        if pos_x < -700.0 {
            transform.translation.x = 700.0;
        }
    }
}
