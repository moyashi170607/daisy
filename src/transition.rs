use bevy::prelude::*;

use crate::GameState;

pub struct TransitionPlugin;

impl Plugin for TransitionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (count_distance, drive_cover));
    }
}

/// 締めの演出設定。シーンが任意で差し込むと「一定距離進んだら手前を覆って次シーンへ」が働く。
/// distance / covering は実行中に使う内部状態なので ..default() で初期化してよい
#[derive(Resource, Default)]
pub struct SceneExit {
    /// 何px前進したら締めの演出を発動するか
    pub goal: f32,
    /// 前進距離を数える速さ（見た目を合わせるため地面の speed と揃える）
    pub speed: f32,
    /// 発動時に手前を横切って視界を覆うオブジェクト
    pub cover_image: &'static str,
    pub cover_src_width: f32,
    pub cover_scale: f32,
    pub cover_y: f32,
    pub cover_speed: f32,
    /// 覆われたあとに遷移する次のシーン
    pub next: GameState,
    pub distance: f32,
    pub covering: bool,
}

/// 手前を横切って視界を覆うオブジェクト
#[derive(Component)]
struct Cover {
    speed: f32,
    kill_x: f32,
    next: GameState,
    triggered: bool,
}

const SCREEN_HALF_W: f32 = 576.0;

/// 右へ進んだぶんの距離をため、goal に達したら覆うオブジェクトを出す
fn count_distance(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    exit: Option<ResMut<SceneExit>>,
) {
    let Some(mut exit) = exit else {
        return;
    };
    if exit.covering {
        return;
    }

    let mut forward = 0.0;
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        forward += 1.0;
    }
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        forward -= 1.0;
    }

    exit.distance = (exit.distance + forward * exit.speed * time.delta_secs()).max(0.0);

    if exit.distance >= exit.goal {
        exit.covering = true;

        // 画面右の外から出して、左の外まで抜けたら消す
        let edge = SCREEN_HALF_W + exit.cover_src_width * exit.cover_scale / 2.0 + 50.0;
        commands.spawn((
            Sprite::from_image(asset_server.load(exit.cover_image)),
            Transform::from_xyz(edge, exit.cover_y, 100.0)
                .with_scale(Vec3::splat(exit.cover_scale)),
            Cover {
                speed: exit.cover_speed,
                kill_x: -edge,
                next: exit.next,
                triggered: false,
            },
        ));
    }
}

/// 覆うオブジェクトを左へ流し、中央に来たら次シーンへ
fn drive_cover(
    time: Res<Time>,
    mut commands: Commands,
    mut next_state: ResMut<NextState<GameState>>,
    mut query: Query<(Entity, &mut Transform, &mut Cover)>,
) {
    for (entity, mut transform, mut cover) in &mut query {
        transform.translation.x -= cover.speed * time.delta_secs();

        // 中央に来て視界を覆った瞬間に切り替える（背後で次シーンが立ち上がる）
        if !cover.triggered && transform.translation.x <= 0.0 {
            cover.triggered = true;
            next_state.set(cover.next);
        }

        if transform.translation.x <= cover.kill_x {
            commands.entity(entity).despawn();
        }
    }
}
