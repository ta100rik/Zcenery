use super::*;

/// Every triangle's front looks the way its corners' normals do.
fn assert_faces_out(mesh: &Mesh) {
    for triangle in mesh.triangles.chunks(3) {
        let [one, two, three] = [0, 1, 2].map(|corner| mesh.corners[triangle[corner] as usize]);
        let front = (two.place - one.place).cross(three.place - one.place);
        let normals = one.normal + two.normal + three.normal;
        assert!(front.length() < 1e-9 || front.dot(normals) > 0.0, "{one:?}");
    }
}

#[test]
fn a_block_stands_on_its_foot_and_faces_out() {
    let mut mesh = Mesh::default();
    mesh.block(Vec3::Y, Vec3::new(2.0, 1.0, 4.0), 0.01, Material::Metal);
    let low = mesh
        .corners
        .iter()
        .fold(Vec3::MAX, |low, c| low.min(c.place));
    let high = mesh
        .corners
        .iter()
        .fold(Vec3::MIN, |high, c| high.max(c.place));
    assert!(low.abs_diff_eq(Vec3::new(-1.0, 1.0, -2.0), 1e-5), "{low}");
    assert!(high.abs_diff_eq(Vec3::new(1.0, 2.0, 2.0), 1e-5), "{high}");
    assert_faces_out(&mesh);
}

#[test]
fn a_tube_faces_out() {
    let mut mesh = Mesh::default();
    mesh.tube(Vec3::ZERO, Vec3::X, 0.1, Material::Metal);
    assert_faces_out(&mesh);
}

#[test]
fn adding_a_mesh_moves_it() {
    let mut post = Mesh::default();
    post.tube(Vec3::ZERO, Vec3::Y, 0.1, Material::Metal);
    let mut both = post.clone();
    both.add(&post, Mat4::from_translation(Vec3::X * 5.0));
    assert_eq!(both.corners.len(), post.corners.len() * 2);
    assert!(
        both.triangles
            .iter()
            .all(|corner| (*corner as usize) < both.corners.len())
    );
    assert!(both.radius() > 5.0 && post.radius() < 1.1);
}
