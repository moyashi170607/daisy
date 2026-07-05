use bevy::prelude::*;

mod bluesky;
mod scene;
mod scroll;
mod sea;
mod title;
mod transition;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "bycycle".into(),
                        resolution: (1152, 648).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .init_state::<GameState>()
        .add_systems(Startup, setup_camera)
        .add_plugins(scroll::ScrollPlugin)
        .add_plugins(transition::TransitionPlugin)
        .add_plugins(title::TitlePlugin)
        .add_plugins(bluesky::BlueSkyPlugin)
        .add_plugins(sea::SeaPlugin)
        .run();
}

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Title, // タイトル画面
    BlueSky, // 草原
    Sea,     // 海
}

fn setup_camera(mut commands: Commands, _asset_server: Res<AssetServer>) {
    commands.spawn((Camera2d, Msaa::Off));
}
