use super::*;

#[test]
fn big_numbers_get_a_space_every_three_digits_d183() {
    assert_eq!(thousands(12_345.4), "12 345");
    assert_eq!(thousands(999.0), "999");
    assert_eq!(thousands(1_000_000.0), "1 000 000");
    assert_eq!(load_colour(0.5), CUE);
    assert_eq!(load_colour(0.9), AMBER);
    assert_eq!(load_colour(1.2), PROG);
}
