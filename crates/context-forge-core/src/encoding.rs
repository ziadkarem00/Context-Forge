use encoding_rs::{UTF_8, UTF_16BE, UTF_16LE, WINDOWS_1252};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodedText {
    Text {
        content: String,
        encoding: String,
        line_count: usize,
    },
    Binary {
        reason: String,
    },
    UnsupportedEncoding {
        reason: String,
    },
}

/// Safely inspect bytes and decode text.
/// Supports UTF-8 (with or without BOM), UTF-16 LE/BE (with BOM), and Windows-1252/Latin-1 fallback
/// only when bytes look cleanly textual (no NULs and minimal control characters).
pub fn decode_bytes_safely(bytes: &[u8]) -> DecodedText {
    if bytes.is_empty() {
        return DecodedText::Text {
            content: String::new(),
            encoding: "utf-8".to_string(),
            line_count: 0,
        };
    }

    // Check UTF-16 BOMs before checking for NUL bytes!
    if bytes.starts_with(&[0xFF, 0xFE]) {
        // Distinguish UTF-32 LE BOM (FF FE 00 00) from UTF-16 LE
        if bytes.starts_with(&[0xFF, 0xFE, 0x00, 0x00]) {
            return DecodedText::UnsupportedEncoding {
                reason: "UTF-32 LE encoding is not currently supported".to_string(),
            };
        }
        let (decoded, _, had_errors) = UTF_16LE.decode(&bytes[2..]);
        if had_errors {
            return DecodedText::UnsupportedEncoding {
                reason: "Invalid UTF-16 LE byte sequence".to_string(),
            };
        }
        let text = normalize_newlines(decoded.into_owned());
        let line_count = count_lines(&text);
        return DecodedText::Text {
            content: text,
            encoding: "utf-16le".to_string(),
            line_count,
        };
    }

    if bytes.starts_with(&[0xFE, 0xFF]) {
        let (decoded, _, had_errors) = UTF_16BE.decode(&bytes[2..]);
        if had_errors {
            return DecodedText::UnsupportedEncoding {
                reason: "Invalid UTF-16 BE byte sequence".to_string(),
            };
        }
        let text = normalize_newlines(decoded.into_owned());
        let line_count = count_lines(&text);
        return DecodedText::Text {
            content: text,
            encoding: "utf-16be".to_string(),
            line_count,
        };
    }

    if bytes.starts_with(&[0x00, 0x00, 0xFE, 0xFF]) {
        return DecodedText::UnsupportedEncoding {
            reason: "UTF-32 BE encoding is not currently supported".to_string(),
        };
    }

    // Sample up to 8 KiB for binary detection (NUL byte or high control-byte density)
    let sample_len = bytes.len().min(8192);
    let sample = &bytes[..sample_len];
    if sample.contains(&0x00) {
        return DecodedText::Binary {
            reason: "Contains NUL bytes (binary content)".to_string(),
        };
    }

    let control_count = sample
        .iter()
        .filter(|&&b| (b < 0x09) || (b > 0x0D && b < 0x20) || b == 0x7F)
        .count();
    if control_count > 0 && (control_count * 100) / sample_len >= 5 {
        return DecodedText::Binary {
            reason: "High density of non-text control bytes".to_string(),
        };
    }

    // UTF-8 BOM
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        let (decoded, _, had_errors) = UTF_8.decode(&bytes[3..]);
        if !had_errors {
            let text = normalize_newlines(decoded.into_owned());
            let line_count = count_lines(&text);
            return DecodedText::Text {
                content: text,
                encoding: "utf-8-bom".to_string(),
                line_count,
            };
        }
    }

    // Strict UTF-8 check
    if let Ok(s) = std::str::from_utf8(bytes) {
        let text = normalize_newlines(s.to_string());
        let line_count = count_lines(&text);
        return DecodedText::Text {
            content: text,
            encoding: "utf-8".to_string(),
            line_count,
        };
    }

    // If invalid UTF-8 and looks strongly binary (too many high bytes or control bytes), reject
    let non_ascii = sample.iter().filter(|&&b| b >= 0x80).count();
    if control_count > 2 || (non_ascii * 100) / sample_len > 35 {
        return DecodedText::UnsupportedEncoding {
            reason: "Invalid UTF-8 and byte distribution appears binary or unsupported encoding"
                .to_string(),
        };
    }

    // Safe Windows-1252 / Latin-1 fallback for legacy text files
    let (decoded, _, had_errors) = WINDOWS_1252.decode(bytes);
    if had_errors {
        return DecodedText::UnsupportedEncoding {
            reason: "File could not be cleanly decoded as UTF-8 or Windows-1252".to_string(),
        };
    }
    let text = normalize_newlines(decoded.into_owned());
    let line_count = count_lines(&text);
    DecodedText::Text {
        content: text,
        encoding: "windows-1252".to_string(),
        line_count,
    }
}

pub fn normalize_newlines(s: String) -> String {
    if !s.contains('\r') {
        return s;
    }
    s.replace("\r\n", "\n").replace('\r', "\n")
}

pub fn count_lines(text: &str) -> usize {
    if text.is_empty() {
        0
    } else {
        text.lines().count()
    }
}
