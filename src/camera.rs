use bevy::{color::palettes::css::WHITE, prelude::*};

pub struct CameraPlugin;
impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_ambient_light, spawn_camera))
            .add_systems(Update, input_handler);
    }
}

fn spawn_ambient_light(mut commands: Commands) {
    commands.insert_resource(AmbientLight {
        color: WHITE.into(),
        brightness: 200.0,
        ..default()
    });
}

#[derive(Component)]
pub struct ActiveCamera;

fn spawn_camera(mut commands: Commands) {
    let chunk_fixpoint = Vec2::new(543480.0, 5956334.0);
    commands.spawn((
        ActiveCamera,
        Camera3d::default(),
        Transform::from_xyz(
            chunk_fixpoint.x - 543468.8,
            50.0,
            chunk_fixpoint.y - 5956373.5,
        )
        .looking_at(Vec3::new(0.0, 0.0, 0.0), Vec3::Y),
    ));
}

fn input_handler(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut camera: Single<&mut Transform, (With<Camera3d>, With<ActiveCamera>)>,
    time: Res<Time>,
) {
    let mut movement = Vec3::ZERO;

    if keyboard_input.pressed(KeyCode::ShiftLeft) {
        movement += Vec3::Y;
    }
    if keyboard_input.pressed(KeyCode::ControlLeft) {
        movement += Vec3::NEG_Y;
    }
    if keyboard_input.pressed(KeyCode::KeyW) {
        movement -= camera.local_z().as_vec3();
    }
    if keyboard_input.pressed(KeyCode::KeyA) {
        movement -= camera.local_x().as_vec3();
    }
    if keyboard_input.pressed(KeyCode::KeyS) {
        movement += camera.local_z().as_vec3();
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        movement += camera.local_x().as_vec3();
    }
    if keyboard_input.pressed(KeyCode::ArrowUp) {
        let dir = camera.local_x();
        camera.rotate_axis(dir, time.delta_secs());
    }
    if keyboard_input.pressed(KeyCode::ArrowLeft) {
        camera.rotate_y(time.delta_secs());
    }
    if keyboard_input.pressed(KeyCode::ArrowDown) {
        let dir = -camera.local_x();
        camera.rotate_axis(dir, time.delta_secs());
    }
    if keyboard_input.pressed(KeyCode::ArrowRight) {
        camera.rotate_y(-time.delta_secs());
    }
    if keyboard_input.pressed(KeyCode::Space) {
        movement *= 4.0;
    }

    camera.translation += movement * time.delta_secs() * 20.0;
}
