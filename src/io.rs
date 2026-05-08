//! Bytes ⇄ String round-trips with encoding and line-ending detection.
//!
//! See `SPEC.md §5` for the policy this module implements.

use std::{
    fmt, fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, anyhow};

/// The text encoding a [`Buffer`](crate::buffer::Buffer) was loaded with.
///
/// New buffers default to [`Encoding::Utf8`] (no BOM).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    /// UTF-8 without a byte-order mark.
    Utf8,
    /// UTF-8 with the leading `EF BB BF` BOM.
    Utf8Bom,
    /// UTF-16 little-endian, with a `FF FE` BOM.
    Utf16Le,
    /// UTF-16 big-endian, with a `FE FF` BOM.
    Utf16Be,
}

impl Encoding {
    /// Short, status-bar-friendly label.
    pub fn label(&self) -> &'static str {
        match self {
            Encoding::Utf8 => "UTF-8",
            Encoding::Utf8Bom => "UTF-8-BOM",
            Encoding::Utf16Le => "UTF-16-LE",
            Encoding::Utf16Be => "UTF-16-BE",
        }
    }
}

impl fmt::Display for Encoding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Line-ending convention preserved across read/write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    /// `\n`
    Lf,
    /// `\r\n`
    Crlf,
}

impl LineEnding {
    /// The platform default: CRLF on Windows, LF elsewhere.
    pub fn platform_default() -> Self {
        if cfg!(windows) {
            LineEnding::Crlf
        } else {
            LineEnding::Lf
        }
    }

    /// Short, status-bar-friendly label.
    pub fn label(&self) -> &'static str {
        match self {
            LineEnding::Lf => "LF",
            LineEnding::Crlf => "CRLF",
        }
    }

    #[allow(dead_code)]
    pub fn as_str(&self) -> &'static str {
        match self {
            LineEnding::Lf => "\n",
            LineEnding::Crlf => "\r\n",
        }
    }
}

impl fmt::Display for LineEnding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Result of [`read_text_file`]: decoded text plus detected encoding & EOL.
#[derive(Debug, Clone)]
pub struct LoadedFile {
    /// Decoded text. Always uses `\n` internally (CRLF/CR are normalized
    /// out); the original line ending is captured in `line_ending`.
    pub text: String,
    pub encoding: Encoding,
    pub line_ending: LineEnding,
}

/// Read a file from disk, sniff its encoding, decode it to a Rust `String`,
/// and detect its dominant line ending.
pub fn read_text_file(path: impl AsRef<Path>) -> Result<LoadedFile> {
    let path = path.as_ref();
    let bytes =
        fs::read(path).with_context(|| format!("failed to read file: {}", path.display()))?;

    let (encoding, decoded) =
        decode(&bytes).with_context(|| format!("failed to decode file: {}", path.display()))?;

    let line_ending = detect_line_ending(&decoded);
    let text = normalize_to_lf(&decoded);

    Ok(LoadedFile {
        text,
        encoding,
        line_ending,
    })
}

/// Encode `text` (which uses `\n` internally) per `encoding` and `line_ending`,
/// then write it to `path`.
pub fn write_text_file(
    path: impl AsRef<Path>,
    text: &str,
    encoding: Encoding,
    line_ending: LineEnding,
) -> Result<()> {
    let path = path.as_ref();
    let denormalized = denormalize_from_lf(text, line_ending);
    let bytes = encode(&denormalized, encoding);
    fs::write(path, bytes).with_context(|| format!("failed to write file: {}", path.display()))
}

/// Show a path in human-readable form, falling back to "Untitled".
#[allow(dead_code)]
pub fn display_path(path: Option<&PathBuf>) -> String {
    path.map(|p| p.display().to_string())
        .unwrap_or_else(|| "Untitled".to_string())
}

/// Show a file name only, falling back to "Untitled".
pub fn display_file_name(path: Option<&PathBuf>) -> String {
    path.and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "Untitled".to_string())
}

// -- Detection / encoding helpers --------------------------------------------

/// Decode `bytes` per the BOM rules in `SPEC.md §5`.
fn decode(bytes: &[u8]) -> Result<(Encoding, String)> {
    if bytes.starts_with(b"\xEF\xBB\xBF") {
        let text = std::str::from_utf8(&bytes[3..])
            .map_err(|e| anyhow!("invalid UTF-8 after BOM: {e}"))?
            .to_string();
        return Ok((Encoding::Utf8Bom, text));
    }

    if bytes.starts_with(b"\xFF\xFE") {
        let text = decode_utf16(&bytes[2..], /* big_endian */ false)?;
        return Ok((Encoding::Utf16Le, text));
    }

    if bytes.starts_with(b"\xFE\xFF") {
        let text = decode_utf16(&bytes[2..], /* big_endian */ true)?;
        return Ok((Encoding::Utf16Be, text));
    }

    let text = std::str::from_utf8(bytes)
        .map_err(|e| anyhow!("file is not valid UTF-8 (no BOM): {e}"))?
        .to_string();
    Ok((Encoding::Utf8, text))
}

fn decode_utf16(bytes: &[u8], big_endian: bool) -> Result<String> {
    if bytes.len() % 2 != 0 {
        return Err(anyhow!("UTF-16 stream has odd byte length"));
    }
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| {
            if big_endian {
                u16::from_be_bytes([c[0], c[1]])
            } else {
                u16::from_le_bytes([c[0], c[1]])
            }
        })
        .collect();

    char::decode_utf16(units)
        .collect::<Result<String, _>>()
        .map_err(|e| anyhow!("invalid UTF-16 surrogate: {e}"))
}

/// Re-encode `text` per the chosen encoding. `text` must already have its
/// line endings denormalized (i.e. `\r\n` for CRLF, `\n` for LF).
fn encode(text: &str, encoding: Encoding) -> Vec<u8> {
    match encoding {
        Encoding::Utf8 => text.as_bytes().to_vec(),
        Encoding::Utf8Bom => {
            let mut bytes = Vec::with_capacity(text.len() + 3);
            bytes.extend_from_slice(b"\xEF\xBB\xBF");
            bytes.extend_from_slice(text.as_bytes());
            bytes
        }
        Encoding::Utf16Le => {
            let mut bytes = Vec::with_capacity(text.len() * 2 + 2);
            bytes.extend_from_slice(b"\xFF\xFE");
            for unit in text.encode_utf16() {
                bytes.extend_from_slice(&unit.to_le_bytes());
            }
            bytes
        }
        Encoding::Utf16Be => {
            let mut bytes = Vec::with_capacity(text.len() * 2 + 2);
            bytes.extend_from_slice(b"\xFE\xFF");
            for unit in text.encode_utf16() {
                bytes.extend_from_slice(&unit.to_be_bytes());
            }
            bytes
        }
    }
}

/// Pick the dominant line ending in `text`.
///
/// CRLF wins ties on Windows, LF wins ties elsewhere.
fn detect_line_ending(text: &str) -> LineEnding {
    let crlf = text.matches("\r\n").count();
    // count standalone \n (every \n that is *not* part of \r\n)
    let total_lf = text.matches('\n').count();
    let lf = total_lf.saturating_sub(crlf);

    match crlf.cmp(&lf) {
        std::cmp::Ordering::Greater => LineEnding::Crlf,
        std::cmp::Ordering::Less => LineEnding::Lf,
        std::cmp::Ordering::Equal => LineEnding::platform_default(),
    }
}

/// Replace `\r\n` and lone `\r` with `\n`.
fn normalize_to_lf(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\r' if i + 1 < bytes.len() && bytes[i + 1] == b'\n' => {
                out.push('\n');
                i += 2;
            }
            b'\r' => {
                out.push('\n');
                i += 1;
            }
            _ => {
                // Walk to the next \r and copy in one shot to keep this O(n).
                let start = i;
                while i < bytes.len() && bytes[i] != b'\r' {
                    i += 1;
                }
                // `text` is valid UTF-8 and we only split on ASCII \r, so
                // this slice is also valid UTF-8.
                out.push_str(&text[start..i]);
            }
        }
    }
    out
}

/// Replace `\n` with the chosen line ending.
fn denormalize_from_lf(text: &str, line_ending: LineEnding) -> String {
    match line_ending {
        LineEnding::Lf => text.to_string(),
        LineEnding::Crlf => text.replace('\n', "\r\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_utf8_bom() {
        let (enc, text) = decode(b"\xEF\xBB\xBFhello").unwrap();
        assert_eq!(enc, Encoding::Utf8Bom);
        assert_eq!(text, "hello");
    }

    #[test]
    fn detects_utf16_le() {
        // "hi" in UTF-16 LE
        let bytes = b"\xFF\xFEh\x00i\x00";
        let (enc, text) = decode(bytes).unwrap();
        assert_eq!(enc, Encoding::Utf16Le);
        assert_eq!(text, "hi");
    }

    #[test]
    fn detects_utf16_be() {
        // "hi" in UTF-16 BE
        let bytes = b"\xFE\xFF\x00h\x00i";
        let (enc, text) = decode(bytes).unwrap();
        assert_eq!(enc, Encoding::Utf16Be);
        assert_eq!(text, "hi");
    }

    #[test]
    fn detects_plain_utf8() {
        let (enc, text) = decode("café".as_bytes()).unwrap();
        assert_eq!(enc, Encoding::Utf8);
        assert_eq!(text, "café");
    }

    #[test]
    fn rejects_invalid_utf8() {
        assert!(decode(b"\xC3\x28").is_err());
    }

    #[test]
    fn line_ending_detection_prefers_dominant() {
        assert_eq!(detect_line_ending("a\r\nb\r\nc\n"), LineEnding::Crlf);
        assert_eq!(detect_line_ending("a\nb\nc\r\n"), LineEnding::Lf);
    }

    #[test]
    fn line_ending_falls_back_to_platform_default() {
        assert_eq!(detect_line_ending(""), LineEnding::platform_default());
        assert_eq!(detect_line_ending("a"), LineEnding::platform_default());
    }

    #[test]
    fn normalize_handles_crlf_cr_lf() {
        assert_eq!(normalize_to_lf("a\r\nb\rc\nd"), "a\nb\nc\nd");
    }

    #[test]
    fn round_trip_utf8_crlf() {
        let original = "line1\r\nline2\r\n";
        let (_enc, decoded) = decode(original.as_bytes()).unwrap();
        let normalized = normalize_to_lf(&decoded);
        let written = denormalize_from_lf(&normalized, LineEnding::Crlf);
        assert_eq!(written, original);
    }
}
