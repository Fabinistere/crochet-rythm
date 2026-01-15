use bevy::prelude::*;

use crate::notes::{Notes, X_DOWN_COLUMN, X_LEFT_COLUMN, X_RIGHT_COLUMN, X_UP_COLUMN, Y_BAR};

pub struct KeyboardPlugin;

impl Plugin for KeyboardPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, control_colors);
    }
}

#[derive(Component)]
pub struct UpColumn;

#[derive(Component)]
pub struct DownColumn;

#[derive(Component)]
pub struct RightColumn;

#[derive(Component)]
pub struct LeftColumn;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let color = Color::WHITE;
    commands.spawn((
        Name::new("left keyboard zone"),
        Mesh2d(meshes.add(Circle::new(50.))),
        MeshMaterial2d(materials.add(color)),
        Transform::from_xyz(X_LEFT_COLUMN, Y_BAR, -1.),
        LeftColumn,
    ));

    commands.spawn((
        Name::new("up keyboard zone"),
        Mesh2d(meshes.add(Circle::new(50.))),
        MeshMaterial2d(materials.add(color)),
        Transform::from_xyz(X_UP_COLUMN, Y_BAR, -1.),
        UpColumn,
    ));

    commands.spawn((
        Name::new("down keyboard zone"),
        Mesh2d(meshes.add(Circle::new(50.))),
        MeshMaterial2d(materials.add(color)),
        Transform::from_xyz(X_DOWN_COLUMN, Y_BAR, -1.),
        DownColumn,
    ));

    commands.spawn((
        Name::new("right keyboard zone"),
        Mesh2d(meshes.add(Circle::new(50.))),
        MeshMaterial2d(materials.add(color)),
        Transform::from_xyz(X_RIGHT_COLUMN, Y_BAR, -1.),
        RightColumn,
    ));
}

fn control_colors(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut materials: ResMut<Assets<ColorMaterial>>,

    mut mesh_materials_query: Query<&mut MeshMaterial2d<ColorMaterial>>,
    left_column_query: Query<Entity, With<LeftColumn>>,
    up_column_query: Query<Entity, With<UpColumn>>,
    down_column_query: Query<Entity, With<DownColumn>>,
    right_column_query: Query<Entity, With<RightColumn>>,
) {
    let up = keyboard_input.pressed(KeyCode::ArrowUp);
    let down = keyboard_input.pressed(KeyCode::ArrowDown);
    let left = keyboard_input.pressed(KeyCode::ArrowLeft);
    let right = keyboard_input.pressed(KeyCode::ArrowRight);

    let pressed_color = Color::BLACK;
    let unpressed_color = Color::WHITE;

    let mut left_color = mesh_materials_query
        .get_mut(left_column_query.single().unwrap())
        .unwrap();
    left_color.0 = materials.add(if left { pressed_color } else { unpressed_color });

    let mut up_color = mesh_materials_query
        .get_mut(up_column_query.single().unwrap())
        .unwrap();
    up_color.0 = materials.add(if up { pressed_color } else { unpressed_color });

    let mut down_color = mesh_materials_query
        .get_mut(down_column_query.single().unwrap())
        .unwrap();
    down_color.0 = materials.add(if down { pressed_color } else { unpressed_color });

    let mut right_color = mesh_materials_query
        .get_mut(right_column_query.single().unwrap())
        .unwrap();
    right_color.0 = materials.add(if right {
        pressed_color
    } else {
        unpressed_color
    });
}

fn control(mut commands: Commands, notes_query: Query<(Entity, &Transform), With<Notes>>) {
    for (note, transform) in &notes_query {
        let y = transform.translation.y;
        if y == Y_BAR {}
    }
}
