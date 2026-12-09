//! Bounded file reads for Steam-owned inputs.

use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::path::Path;

/// Reads at most `max_bytes`, failing if the file is larger. This keeps a
/// corrupt or replaced Steam file from consuming unbounded memory.
pub fn read_bounded(path: &Path, max_bytes: u64) -> io::Result<Vec<u8>> {
    let file = File::open(path)?;
    let mut reader = file.take(max_bytes.saturating_add(1));
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes)?;

    if bytes.len() as u64 > max_bytes {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("file exceeds the {max_bytes}-byte read limit"),
        ));
    }

    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn accepts_the_limit_and_rejects_larger_files() {
        let mut file = NamedTempFile::new().expect("temp file");
        file.write_all(b"12345").expect("write fixture");

        assert_eq!(read_bounded(file.path(), 5).expect("exact limit"), b"12345");

        let error = read_bounded(file.path(), 4).expect_err("over limit");
        assert_eq!(error.kind(), ErrorKind::InvalidData);
    }
}
