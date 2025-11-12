use crate::{
    platform::*,
    rail::{Rail, spawn_railway_markers},
};
use bevy::{color::palettes::css::SILVER, prelude::*};

pub struct DemoPlugin;

impl Plugin for DemoPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_area);
    }
}

fn spawn_area(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let chunk_fixpoint = Vec2::new(543480.0, 5956334.0);

    commands.spawn((
        Mesh3d(
            meshes.add(
                Plane3d::default()
                    .mesh()
                    .size(500.0, 500.0)
                    .subdivisions(10),
            ),
        ),
        MeshMaterial3d(materials.add(Color::from(SILVER))),
        Transform::from_xyz(
            chunk_fixpoint.x - 543468.8,
            0.0,
            chunk_fixpoint.y - 5956373.5,
        ),
    ));

    let rail = Rail {
        points: vec![
            vec3(543472.87, 0.0, 5956378.02),
            vec3(543474.61, 0.0, 5956368.03),
            vec3(543480.33, 0.0, 5956334.81),
        ],
    };
    spawn_railway_markers(
        chunk_fixpoint,
        rail,
        &mut commands,
        &mut meshes,
        &mut materials,
    );

    let platform = Platform {
        points: vec![
            // 0 track 3 edge
            vec3(543454.41, 0.76, 5956476.99), // 12
            vec3(543458.31, 0.76, 5956454.99), // 11
            vec3(543462.14, 0.76, 5956433.56), // 10
            vec3(543462.69, 0.76, 5956430.56), // 9
            vec3(543467.14, 0.76, 5956405.34), // 8
            vec3(543467.56, 0.76, 5956402.90), // 7
            vec3(543474.61, 0.76, 5956360.79), // 6
            vec3(543483.67, 0.76, 5956308.47), // 5
            vec3(543489.25, 0.76, 5956276.04), // 4
            vec3(543494.96, 0.76, 5956243.38), // 3
            vec3(543500.04, 0.76, 5956214.16), // 2
            vec3(543505.48, 0.76, 5956182.17), // 1
            // 1 southern ende
            vec3(543503.51, 0.76, 5956181.82), // 4
            vec3(543492.39, 0.76, 5956242.91), // 3
            vec3(543487.88, 0.76, 5956267.23), // 2
            vec3(543483.20, 0.76, 5956266.41), // 1
            // 2 - track 2 edge
            vec3(543483.20, 0.76, 5956266.41), // 1
            vec3(543481.61, 0.76, 5956274.74), // 2
            vec3(543476.10, 0.76, 5956307.18), // 3
            vec3(543467.17, 0.76, 5956359.50), // 4
            vec3(543459.33, 0.76, 5956401.37), // 5
            vec3(543458.85, 0.76, 5956403.71), // 6
            vec3(543454.14, 0.76, 5956428.81), // 7
            vec3(543453.58, 0.76, 5956431.92), // 8
            vec3(543445.33, 0.76, 5956475.57), // 9
            vec3(543438.96, 0.76, 5956507.78), // 10
            vec3(543432.56, 0.76, 5956544.32), // 11
            vec3(543429.09, 0.76, 5956562.87), // 12
            vec3(543428.67, 0.76, 5956565.09), // 13
            // 3 northern ende
            vec3(543428.67, 0.76, 5956565.09), // 10
            vec3(543432.16, 0.76, 5956565.68), // 9
            vec3(543433.67, 0.76, 5956566.03), // 8
            vec3(543434.93, 0.76, 5956566.26), // 7
            vec3(543436.24, 0.76, 5956559.27), // 6
            vec3(543432.95, 0.76, 5956558.68), // 5
            vec3(543435.52, 0.76, 5956544.79), // 4
            vec3(543441.92, 0.76, 5956508.36), // 3
            vec3(543448.36, 0.76, 5956475.93), // 2
            vec3(543454.41, 0.76, 5956476.99), // 1
        ],
    };

    spawn_platform_markers(
        chunk_fixpoint,
        platform,
        &mut commands,
        &mut meshes,
        &mut materials,
    );
}
