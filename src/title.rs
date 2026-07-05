use bevy::prelude::*;

// main.rs で定義した共有の型を借りてくる（crate = このクレートのルート = main.rs）
use crate::GameState;

pub struct TitlePlugin;

#[derive(Component)]
struct WaitTimer(Timer);

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Title), spawn_title)
            // Title の間だけ毎フレーム動かす
            .add_systems(Update, timer_timeout.run_if(in_state(GameState::Title)));
    }
}

fn spawn_title(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        WaitTimer(Timer::from_seconds(2.0, TimerMode::Once)),
        DespawnOnExit(GameState::Title), // Title を抜けたら自動で削除
    ));

    commands.spawn((
        Sprite::from_image(asset_server.load("img/logo.png")),
        Transform::from_xyz(0.0, 0.0, 7.0).with_scale(Vec3::splat(5.0)),
        DespawnOnExit(GameState::Title),
    ));
}

fn timer_timeout(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut WaitTimer)>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    for (entity, mut wait) in &mut query {
        // 経過時間ぶんタイマーを進める
        wait.0.tick(time.delta());

        // 時間が来たら実行
        if wait.0.just_finished() {
            commands.entity(entity).remove::<WaitTimer>();

            next_state.set(GameState::BlueSky);
        }
    }
}
