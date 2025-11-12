use bevy::prelude::*;
pub struct Rail {
    pub points: Vec<Vec3>,
}

pub fn spawn_railway_markers(
    fixpoint: Vec2,
    rail: Rail,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    rail.points.iter().for_each(|p| {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
            MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
            Transform::from_xyz(fixpoint.x - p.x, p.y, fixpoint.y - p.z),
        ));
    });
}
