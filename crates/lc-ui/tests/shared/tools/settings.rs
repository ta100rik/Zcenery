use super::*;

#[test]
fn studio_and_console_each_show_only_their_own_sections() {
    let studio = sections(true);
    assert!(studio.contains(&Section::Profile) && !studio.contains(&Section::Screens));
    let console = sections(false);
    assert!(console.contains(&Section::Screens) && !console.contains(&Section::Profile));
    assert_eq!(studio[0], Section::General);
    assert_eq!(console[0], Section::General);
}
