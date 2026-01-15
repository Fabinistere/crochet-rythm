#![allow(clippy::pedantic, clippy::nursery, clippy::too_many_arguments)]

use bevy::prelude::*;
// use bevy_rapier2d::prelude::*;

mod debug;
mod keyboard;
pub mod notes;

// dark blue #213757 = 33/255, 55/255, 87/255
pub const BACKGROUND_COLOR_INMENU: Color = Color::srgb(33. / 255., 55. / 255., 87. / 255.);

fn main() {
    let mut app = App::new();

    app
        // .insert_resource(Msaa::Off)
        .insert_resource(ClearColor(BACKGROUND_COLOR_INMENU))
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Crochet Impulsor 2000".to_string(),
                        // vsync: true,
                        ..Window::default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
            debug::DebugPlugin,
            notes::NotePlugin,
            keyboard::KeyboardPlugin,
        ))
        .add_systems(Startup, game_setup);

    app.run();
}

fn game_setup(mut commands: Commands) {
    // rapier_config.gravity = Vect::ZERO;

    commands.spawn(Camera2d);
}
