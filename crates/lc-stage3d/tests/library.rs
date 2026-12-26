use super::*;

fn library() -> Library {
    Library::read().expect("all models")
}

#[test]
fn every_model_is_in_the_files_in_detail_and_plain() {
    let library = library();
    for models in [&library.detailed, &library.plain] {
        assert_eq!(models.len(), Model::ALL.len());
        for (model, mesh) in models {
            assert!(!mesh.triangles.is_empty(), "{model:?}");
            let corners = mesh.corners.len();
            assert!(mesh.triangles.iter().all(|c| (*c as usize) < corners));
        }
    }
}

#[test]
fn a_plain_model_has_far_fewer_triangles_and_about_the_same_size() {
    let library = library();
    for (model, detailed) in &library.detailed {
        let plain = &library.plain[model];
        assert!(
            plain.triangles.len() * 3 < detailed.triangles.len(),
            "{model:?}"
        );
        // It may miss a cable, but never sticks out of the detailed one.
        let share = plain.radius() / detailed.radius();
        assert!((0.5..1.05).contains(&share), "{model:?}: {share}");
    }
}

#[test]
fn a_light_that_glows_in_detail_glows_plain() {
    use crate::materials::Material;
    let library = library();
    let glows = |mesh: &Mesh| mesh.corners.iter().any(|c| c.material == Material::Lens);
    for (model, detailed) in &library.detailed {
        assert_eq!(glows(detailed), glows(&library.plain[model]), "{model:?}");
    }
}

#[test]
fn models_have_real_sizes() {
    let models = library().detailed;
    let tall = |model| {
        let heights = models[&model].corners.iter().map(|corner| corner.place.y);
        heights.fold(0.0, f32::max)
    };
    assert!((1.5..2.3).contains(&tall(Model::Singer)));
    assert!((0.7..1.1).contains(&tall(Model::Chair)));
}
