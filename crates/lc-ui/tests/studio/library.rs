use super::encode;

#[test]
fn a_search_goes_safely_in_the_address_d187() {
    assert_eq!(encode("club & bar"), "club%20%26%20bar");
    assert_eq!(encode("a-b_c.d~e"), "a-b_c.d~e");
}
