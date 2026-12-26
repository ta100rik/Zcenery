use super::*;

#[test]
fn every_material_has_its_own_row_of_numbers() {
    let rows = numbers();
    assert_eq!(rows.len(), Material::ALL.len() * SURFACE_NUMBERS);
    for (row, material) in Material::ALL.into_iter().enumerate() {
        assert_eq!(material as usize, row, "{material:?}");
    }
}

#[test]
fn an_unknown_material_is_refused() {
    assert_eq!(Material::named("metal"), Some(Material::Metal));
    assert_eq!(Material::named("jelly"), None);
}

#[test]
fn colours_become_amounts_of_light() {
    assert_eq!(linear(0xFF_FF_FF), Vec3::ONE);
    assert_eq!(linear(0), Vec3::ZERO);
}
