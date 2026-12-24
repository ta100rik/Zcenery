use super::*;

#[test]
fn every_ready_stage_fits_its_room() {
    for stage in READY_STAGES {
        assert_eq!(stage.room.fitted(), stage.room, "{}", stage.name);
        let (x_from, x_to, z_from, z_to) = stage.room.area();
        for piece in stage.pieces {
            let [x, z] = piece.at;
            assert!(
                x >= x_from && x <= x_to && z >= z_from && z <= z_to,
                "{} {:?}",
                stage.name,
                piece
            );
            assert!(
                piece.size[2] < stage.room.height,
                "{} {:?} under the roof",
                stage.name,
                piece
            );
        }
    }
}
