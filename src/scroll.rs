use bevy::prelude::*;

pub struct ScrollPlugin;

impl Plugin for ScrollPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (scroll_objects, scroll_loops, auto_scroll));
    }
}

/// 個別に流れて端まで来たら反対側へ戻る物体。wrap は折り返す距離
#[derive(Component)]
pub struct Scrollable {
    pub speed: f32,
    pub wrap: f32,
}

/// 2枚1組で継ぎ目なくループする背景タイル。width は1枚の表示幅
#[derive(Component)]
pub struct Looping {
    pub width: f32,
    pub speed: f32,
}

/// 入力に関係なく一定速度で流れ続け、端まで来たら反対側へ戻る物体。
/// speed が正で左（奥→手前の進行方向）へ、負で右へ流れる
#[derive(Component)]
pub struct AutoScroll {
    pub speed: f32,
    pub wrap: f32,
}

fn input_dir(keys: &ButtonInput<KeyCode>) -> f32 {
    let mut dir = 0.0;
    // if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
    //     dir += 1.0;
    // }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        dir -= 1.0;
    }
    dir
}

fn scroll_objects(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<(&mut Transform, &Scrollable)>,
) {
    let dir = input_dir(&keys);

    for (mut transform, scrollable) in &mut query {
        transform.translation.x += dir * scrollable.speed * time.delta_secs();

        if transform.translation.x < -scrollable.wrap {
            transform.translation.x = scrollable.wrap;
        } else if transform.translation.x > scrollable.wrap {
            transform.translation.x = -scrollable.wrap;
        }
    }
}

fn scroll_loops(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<(&mut Transform, &Looping)>,
) {
    let dir = input_dir(&keys);

    for (mut transform, looping) in &mut query {
        transform.translation.x += dir * looping.speed * time.delta_secs();

        if transform.translation.x < -looping.width {
            transform.translation.x += 2.0 * looping.width;
        } else if transform.translation.x > looping.width {
            transform.translation.x -= 2.0 * looping.width;
        }
    }
}

fn auto_scroll(time: Res<Time>, mut query: Query<(&mut Transform, &AutoScroll)>) {
    for (mut transform, auto) in &mut query {
        transform.translation.x -= auto.speed * time.delta_secs();

        if transform.translation.x < -auto.wrap {
            transform.translation.x = auto.wrap;
        } else if transform.translation.x > auto.wrap {
            transform.translation.x = -auto.wrap;
        }
    }
}
