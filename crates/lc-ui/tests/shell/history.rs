use super::content;

#[test]
fn a_save_of_the_same_show_is_no_new_commit_d175() {
    assert_eq!(
        content(r#"{"name":"Gig","saved":"10:00","fixtures":[1]}"#),
        content(r#"{"name":"Gig","saved":"11:00","fixtures":[1]}"#)
    );
    assert_ne!(
        content(r#"{"name":"Gig","fixtures":[1]}"#),
        content(r#"{"name":"Gig","fixtures":[1,2]}"#)
    );
}
