use super::*;
use std::io::Write;

/// A `.tar.gz` holding these files, written the way GitHub does (ustar headers).
pub(crate) fn tar_gz(files: &[(&str, &str)]) -> Vec<u8> {
    let mut tar = Vec::new();
    for (path, content) in files {
        let mut header = [0u8; BLOCK];
        header[..path.len()].copy_from_slice(path.as_bytes());
        let size = format!("{:011o}", content.len());
        header[124..135].copy_from_slice(size.as_bytes());
        header[156] = b'0';
        header[257..262].copy_from_slice(b"ustar");
        tar.extend_from_slice(&header);
        tar.extend_from_slice(content.as_bytes());
        tar.resize(tar.len().div_ceil(BLOCK) * BLOCK, 0);
    }
    tar.extend_from_slice(&[0u8; 2 * BLOCK]);
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(&tar).unwrap();
    gz.finish().unwrap()
}

#[test]
fn reads_the_files_it_is_asked_for() {
    let gz = tar_gz(&[
        ("a/one.json", "{\"n\":1}"),
        ("a/two.txt", "two"),
        ("a/three.json", ""),
    ]);
    let files = files_where(&gz, |path| path.ends_with(".json")).unwrap();
    let paths: Vec<&str> = files.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(paths, ["a/one.json", "a/three.json"]);
    assert_eq!(files[0].1, b"{\"n\":1}");
}

#[test]
fn a_cut_off_download_is_an_error() {
    let gz = tar_gz(&[("big.json", &"x".repeat(2000))]);
    let mut tar = Vec::new();
    flate2::read::GzDecoder::new(&gz[..])
        .read_to_end(&mut tar)
        .unwrap();
    tar.truncate(1000);
    let mut cut = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    cut.write_all(&tar).unwrap();
    assert!(files_where(&cut.finish().unwrap(), |_| true).is_err());
}
