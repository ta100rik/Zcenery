use super::*;

#[test]
fn a_history_on_the_stick_keeps_the_consoles_commits_d175() {
    let dir = std::env::temp_dir().join(format!("zc-hist-{}", std::process::id()));
    let (ours, stick) = (dir.join("ours"), dir.join("stick"));
    for (place, lines, show) in [(&ours, "a\nb\n", "b.zhow"), (&stick, "a\nc\n", "c.zhow")] {
        std::fs::create_dir_all(place.join("shows")).unwrap();
        std::fs::write(place.join("log.jsonl"), lines).unwrap();
        std::fs::write(place.join("shows").join(show), "{}").unwrap();
    }
    join_history(&ours, &stick).unwrap();
    assert_eq!(
        std::fs::read_to_string(stick.join("log.jsonl")).unwrap(),
        "a\nc\nb\n"
    );
    assert!(stick.join("shows/b.zhow").is_file() && stick.join("shows/c.zhow").is_file());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn writes_and_checks_every_byte_d186() {
    let dir = std::env::temp_dir().join(format!("zcenery-stick-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let image = dir.join("image.iso");
    let device = dir.join("device");
    let data: Vec<u8> = (0..5_000_000u32).map(|n| (n % 251) as u8).collect();
    std::fs::write(&image, &data).unwrap();
    std::fs::write(&device, vec![0xFFu8; 6_000_000]).unwrap();
    let mut last = (0, 0);
    copy_and_check(&image, &device, |done, total| last = (done, total)).unwrap();
    assert_eq!(last, (10_000_000, 10_000_000), "written, then checked");
    let back = std::fs::read(&device).unwrap();
    assert_eq!(&back[..data.len()], &data[..]);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_job_goes_through_the_command_line_d186() {
    let job = Job {
        image: "/tmp/z.iso".into(),
        disk: Disk {
            path: "/dev/sdb".into(),
            name: "X".into(),
            bytes: 32,
        },
        backup: "/home/dj/backup".into(),
        shows: vec!["/tmp/a b.zhow".into()],
        progress: "/tmp/p".into(),
    };
    let args = job.args();
    assert_eq!(args[0], "--write-stick");
    let back = Job::from_args(&args[1..]).unwrap();
    assert_eq!(back.disk.path, "/dev/sdb");
    assert_eq!(back.disk.bytes, 32);
    assert_eq!(back.shows, job.shows);
    assert!(Job::from_args(&args[1..3]).is_none());
}
