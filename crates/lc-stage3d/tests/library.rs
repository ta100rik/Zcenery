use super::*;

#[test]
fn every_model_is_in_the_files() {
    let models = read_all().expect("all models");
    assert_eq!(models.len(), Model::ALL.len());
    for (model, mesh) in &models {
        assert!(!mesh.triangles.is_empty(), "{model:?}");
        assert!(
            mesh.triangles
                .iter()
                .all(|c| (*c as usize) < mesh.corners.len())
        );
    }
}

#[test]
fn models_have_real_sizes() {
    let models = read_all().expect("all models");
    let tall = |model| {
        let heights = models[&model].corners.iter().map(|corner| corner.place.y);
        heights.fold(0.0, f32::max)
    };
    assert!((1.5..2.3).contains(&tall(Model::Singer)));
    assert!((0.7..1.1).contains(&tall(Model::Chair)));
}
