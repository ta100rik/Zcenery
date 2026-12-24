//! Reads the files out of a `.tar.gz`, such as the Open Fixture Library's download from
//! GitHub. Only plain files; folders, links and the extra headers GitHub adds are skipped.

use std::io::Read;

/// One block of a tar file: every header and every file's content fills whole blocks.
const BLOCK: usize = 512;

/// The plain files in `gz` whose path passes `keep`, each with its path and content.
///
/// # Errors
/// It is not gzip, or the tar inside is cut off or broken.
pub fn files_where(
    gz: &[u8],
    keep: impl Fn(&str) -> bool,
) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut tar = Vec::new();
    flate2::read::GzDecoder::new(gz)
        .read_to_end(&mut tar)
        .map_err(|err| format!("could not unpack: {err}"))?;
    let mut files = Vec::new();
    let mut at = 0;
    while at + BLOCK <= tar.len() {
        let header = &tar[at..at + BLOCK];
        // Two empty blocks end the file.
        if header.iter().all(|&byte| byte == 0) {
            break;
        }
        let size = usize::from_str_radix(field(&header[124..136]).trim(), 8)
            .map_err(|_| "a broken tar header".to_owned())?;
        let start = at + BLOCK;
        let end = start + size;
        if end > tar.len() {
            return Err("the download was cut off".into());
        }
        let is_plain_file = matches!(header[156], b'0' | 0);
        let path = path_of(header);
        if is_plain_file && keep(&path) {
            files.push((path, tar[start..end].to_vec()));
        }
        at = start + size.div_ceil(BLOCK) * BLOCK;
    }
    Ok(files)
}

/// A header's path: the ustar prefix (for long paths), then the name.
fn path_of(header: &[u8]) -> String {
    let (prefix, name) = (field(&header[345..500]), field(&header[0..100]));
    if prefix.is_empty() {
        name
    } else {
        format!("{prefix}/{name}")
    }
}

/// A text field of a header, up to its first zero byte.
fn field(bytes: &[u8]) -> String {
    let end = bytes
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

#[cfg(test)]
#[path = "../../tests/online/tar_gz.rs"]
pub(crate) mod tests;
