use bevy::prelude::*;

mod bluesky;
mod title;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "bycycle".into(),
                resolution: (1152, 648).into(),
                ..default()
            }),
            ..default()
        }))
        .init_state::<GameState>()
        .add_systems(Startup, setup_camera)
        .add_plugins(title::TitlePlugin)
        .add_plugins(bluesky::BlueSkyPlugin)
        .run();
}

#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Title, // タイトル画面
    BlueSky, //草原
}

fn setup_camera(mut commands: Commands, _asset_server: Res<AssetServer>) {
    commands.spawn(Camera2d);
}
