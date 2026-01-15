use bevy::prelude::*;
use rand::prelude::*;

pub struct NotePlugin;

impl Plugin for NotePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SpawnTimer {
            timer: Timer::from_seconds(0.5, TimerMode::Repeating),
        })
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                notes_movement,
                spawn_timer,
                // spawn_notes
            ),
        );
    }
}

pub const Y_BAR: f32 = -300.;
pub const Y_FAILURE: f32 = Y_BAR - 100.;
pub const X_LEFT_COLUMN: f32 = -300.;
pub const X_UP_COLUMN: f32 = -100.;
pub const X_DOWN_COLUMN: f32 = 100.;
pub const X_RIGHT_COLUMN: f32 = 300.;

#[derive(Component)]
pub struct Notes {
    pub speed: f32,
}

#[derive(Component)]
pub struct Bar;

#[derive(Resource)]
pub struct SpawnTimer {
    /// repeating timer
    timer: Timer,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let color = Color::hsl(360., 0.95, 0.7);
    commands.spawn((
        Name::new("bottom bar"),
        Mesh2d(meshes.add(Segment2d::new(Vec2::new(-500.0, 0.), Vec2::new(500.0, 0.)))),
        MeshMaterial2d(materials.add(color)),
        Transform::from_xyz(0., Y_BAR, 0.),
        Bar,
    ));
}

fn spawn_timer(
    mut commands: Commands,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut spawn_timer_resource: ResMut<SpawnTimer>,
) {
    spawn_timer_resource.timer.tick(time.delta());
    if spawn_timer_resource.timer.is_finished() {
        // random column -> spawn a note
        let mut rng = rand::rng();

        let columns = [X_LEFT_COLUMN, X_UP_COLUMN, X_DOWN_COLUMN, X_RIGHT_COLUMN];
        let random_column = columns.choose(&mut rng).unwrap();

        let color = Color::hsl(360., 0.95, 0.7);
        commands.spawn((
            Name::new("note"),
            Mesh2d(meshes.add(Circle::new(50.))),
            MeshMaterial2d(materials.add(color)),
            Transform::from_xyz(*random_column, 150., 0.),
            Notes { speed: 200. },
        ));
    }
}

fn spawn_notes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let color = Color::hsl(360., 0.95, 0.7);

    commands.spawn((
        Name::new("note"),
        Mesh2d(meshes.add(Circle::new(50.))),
        MeshMaterial2d(materials.add(color)),
        Transform::from_xyz(0., 150., 0.0),
        Notes { speed: 200. },
    ));
}

fn notes_movement(
    mut commands: Commands,
    timer: Res<Time>,
    // bar_query: Query<&Transform, With<Bar>>
    mut notes_query: Query<(Entity, &Notes, &mut Transform)>,
) {
    // if let Ok(bar_transform) = bar_query.get_single() {
    for (note_entity, note, mut transform) in &mut notes_query {
        if transform.translation.y >= Y_FAILURE {
            transform.translation.y -= note.speed * timer.delta_secs();
        } else {
            // println!("despawn {note_entity}");
            commands.entity(note_entity).despawn();
        }
    }
    // }
}
