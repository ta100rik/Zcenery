use super::page::pdf_string;
use super::*;

fn text_of(pdf: &[u8]) -> String {
    String::from_utf8_lossy(pdf).into_owned()
}

#[test]
fn the_paperwork_is_a_pdf_with_patch_plot_and_running_order_d179() {
    let engine = Engine::new(crate::generic_example());
    let pdf = engine.paperwork();
    let text = text_of(&pdf);
    assert!(text.starts_with("%PDF-1.4"));
    assert!(text.trim_end().ends_with("%%EOF"));
    for heading in [
        "(Patch sheet)",
        "(Lighting plot)",
        "(Running order)",
        "(Audience)",
    ] {
        assert!(text.contains(heading), "{heading}");
    }
    // Every fixture is on the patch sheet with its address, and on the plot.
    for fixture in &engine.show.fixtures {
        let address = format!("({}.{:03})", fixture.universe, fixture.addr);
        assert!(text.contains(&address), "{address}");
    }
    // Every song and scene of the line-up.
    for artist in &engine.show.lineup.artists {
        for song in &artist.songs {
            assert!(text.contains(&song.name), "{}", song.name);
            for scene in &song.scenes {
                assert!(text.contains(&scene.name), "{}", scene.name);
            }
        }
    }
}

#[test]
fn the_pdf_points_to_every_object_where_it_is_d179() {
    let pdf = Engine::new(crate::generic_example()).paperwork();
    let text = text_of(&pdf);
    let xref: usize = text
        .rsplit("startxref\n")
        .next()
        .and_then(|tail| tail.lines().next())
        .and_then(|line| line.parse().ok())
        .expect("startxref");
    assert!(text[xref..].starts_with("xref"));
    let table: Vec<&str> = text[xref..]
        .lines()
        .skip(3)
        .take_while(|line| line.ends_with(" n "))
        .collect();
    assert!(
        table.len() >= 7,
        "fonts, catalog, pages and at least 3 pages"
    );
    for (index, line) in table.iter().enumerate() {
        let at: usize = line[..10].parse().expect("offset");
        assert!(
            text[at..].starts_with(&format!("{} 0 obj", index + 1)),
            "object {}",
            index + 1
        );
    }
    // Each content stream is as long as it says.
    for part in text.split("<< /Length ").skip(1) {
        let length: usize = part
            .split(' ')
            .next()
            .and_then(|n| n.parse().ok())
            .expect("length");
        let body = part.split_once("stream\n").expect("stream").1;
        assert!(body[length..].starts_with("endstream"));
    }
}

#[test]
fn accents_and_brackets_are_safe_in_pdf_text_d179() {
    assert_eq!(pdf_string("Café (live) \\"), "(Caf\\351 \\(live\\) \\\\)");
    assert_eq!(pdf_string("a – b…"), "(a \\226 b\\205)");
    assert_eq!(pdf_string("♪"), "(?)");
}

#[test]
fn a_long_show_runs_onto_more_pages_and_an_empty_one_still_prints_d179() {
    let mut show = crate::generic_example();
    let first = show.fixtures[0].clone();
    for index in 0..80 {
        let mut more = first.clone();
        more.id = 5000 + index;
        more.addr = 1 + u16::try_from(index).unwrap_or(0) * 4;
        more.universe = 3;
        show.fixtures.push(more);
    }
    let text = text_of(&Engine::new(show).paperwork());
    assert!(
        text.matches("(Patch sheet)").count() >= 3,
        "the patch runs over pages"
    );
    let mut engine = Engine::new(Show::new("Empty"));
    engine.show.lineup.artists.clear();
    let empty = text_of(&engine.paperwork());
    assert!(empty.contains("(No fixtures in this show yet.)"));
    assert!(empty.contains("(No artists in the line-up yet.)"));
}
