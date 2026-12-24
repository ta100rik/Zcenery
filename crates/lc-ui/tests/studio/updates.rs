#[test]
fn sizes_read_in_megabytes_scrum26() {
    assert_eq!(super::megabytes(12_345_678), "12.3 MB");
}
