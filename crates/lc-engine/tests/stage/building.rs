#[test]
fn every_ready_stage_name_is_translated() {
    let names: Vec<&str> = lc_model::READY_STAGES
        .iter()
        .map(|stage| stage.name)
        .collect();
    assert_eq!(names, super::READY_NAMES);
}
