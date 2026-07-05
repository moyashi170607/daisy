use bevy::prelude::*;

use crate::GameState;
use crate::scroll::Looping;

#[derive(Component)]
pub struct Player;

/// spawn_looping_layer に渡す、2枚1組でループする背景・地面レイヤーの記述
pub struct LoopLayer {
    pub image: &'static str,
    pub src_width: f32,
    pub scale: f32,
    pub y: f32,
    pub z: f32,
    pub speed: f32,
}

/// 2枚1組で継ぎ目なくループするレイヤーを spawn する。state を抜けたら自動で消える
pub fn spawn_looping_layer(
    commands: &mut Commands,
    asset_server: &AssetServer,
    state: GameState,
    layer: LoopLayer,
) {
    let image = asset_server.load(layer.image);
    let width = layer.src_width * layer.scale;
    for i in 0..2 {
        commands.spawn((
            Sprite::from_image(image.clone()),
            Transform::from_xyz(i as f32 * width, layer.y, layer.z)
                .with_scale(Vec3::splat(layer.scale)),
            Looping {
                width,
                speed: layer.speed,
            },
            DespawnOnExit(state),
        ));
    }
}
