use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use i_triangle::float::triangulatable::Triangulatable;

pub struct Platform {
    pub points: Vec<Vec3>,
}

pub fn spawn_platform_markers(
    fixpoint: Vec2,
    platform: Platform,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    let platform_mesh_handle: Handle<Mesh> =
        meshes.add(create_platform_mesh(fixpoint, platform.points));

    commands.spawn((
        Mesh3d(platform_mesh_handle),
        MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
    ));
}

fn create_platform_mesh(fixpoint: Vec2, points: Vec<Vec3>) -> Mesh {
    let points: Vec<Vec3> = points
        .iter()
        .flat_map(|p| {
            [
                vec3(fixpoint.x - p.x, p.y, fixpoint.y - p.z),
                vec3(fixpoint.x - p.x, 0.0, fixpoint.y - p.z),
            ]
        })
        .collect();
    let len = points.len() as u32;
    let mut indicies: Vec<u32> = (0..len / 2)
        .flat_map(|i| {
            [
                i * 2,
                i * 2 + 1,
                (i * 2 + 2) % len,
                (i * 2 + 2) % len,
                i * 2 + 1,
                (i * 2 + 3) % len,
            ]
        })
        .collect();
    indicies.append(
        &mut triangulate_polygon_3d(
            points
                .iter()
                .enumerate()
                .filter(|(i, _)| i % 2 == 0)
                .map(|(_, v)| v.clone()),
        )
        .into_iter()
        .map(|i| i * 2)
        .collect(),
    );

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_indices(Indices::U32(indicies))
}

/// triangulate a polygon based on x and z coordinates.
/// ignore the y coordinate for now.
fn triangulate_polygon_3d(polygon: impl Iterator<Item = Vec3>) -> Vec<u32> {
    let points: Vec<[f32; 2]> = polygon.map(|p| [p.x, p.z]).collect();
    let triangulation = vec![points.clone(), vec![]]
        .triangulate()
        .into_delaunay()
        .to_triangulation::<u32>();
    let mut res_indices: Vec<u32> = triangulation
        .indices
        .iter()
        .map(|&result_i| {
            let result_vec = triangulation.points[result_i as usize];
            let i = points
                .iter()
                .position(|&input_vec| input_vec == result_vec)
                .unwrap();
            i as u32
        })
        .collect();
    (0..res_indices.len()).step_by(3).for_each(|i| {
        res_indices.swap(i + 1, i + 2);
    });
    res_indices
}
