//! Naming, checking and writing downloaded documents.

use std::io;
use std::path::{Path, PathBuf};

const MAX_NAME: usize = 80;

/// A safe file name for `<kind>_<title>.pdf`.
/// Ports `safeFilename` from `web_app/src/lib/files.ts` (without its accent folding).
pub fn pdf_name(kind: &str, title: &str) -> String {
    let mut stem = String::new();
    let mut replacing = false;
    for c in format!("{kind}_{title}").chars() {
        let allowed = c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
        if allowed {
            stem.push(c);
        } else if !replacing {
            stem.push('_');
        }
        replacing = !allowed;
    }
    let trimmed = stem.trim_matches(['.', '_', '-']);
    let short = &trimmed[..trimmed.len().min(MAX_NAME)]; // ASCII only, so any index is a boundary
    format!("{}.pdf", if short.is_empty() { "document" } else { short })
}

/// Whether the bytes look like a PDF, so an error page is never saved as one.
pub fn is_pdf(bytes: &[u8]) -> bool {
    bytes.starts_with(b"%PDF")
}

/// Writes `bytes` to `path`, replacing an existing file only once the new one is complete.
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut partial = path.as_os_str().to_owned();
    partial.push(".part");
    let partial = PathBuf::from(partial);
    let result = std::fs::write(&partial, bytes).and_then(|()| std::fs::rename(&partial, path));
    if result.is_err() {
        // nothing more to do if the leftover cannot be removed either
        let _ = std::fs::remove_file(&partial);
    }
    result
}

/// Folder the save dialog opens in: Downloads if there is one, otherwise the home folder.
pub fn save_dir() -> PathBuf {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_default();
    let downloads = home.join("Downloads");
    if downloads.is_dir() { downloads } else { home }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_keep_only_safe_characters() {
        for (kind, title, expected) in [
            ("KRS", "2023/2024 Ganjil", "KRS_2023_2024_Ganjil.pdf"),
            ("KHS", "../../etc/passwd", "KHS_.._.._etc_passwd.pdf"),
            ("KRS", "Semester é  ü", "KRS_Semester.pdf"),
            ("KRS", "", "KRS.pdf"),
            ("KRS", "-", "KRS.pdf"),
        ] {
            assert_eq!(pdf_name(kind, title), expected, "{title:?}");
        }
        let long = pdf_name("KRS", &"a".repeat(300));
        assert_eq!(long.len(), MAX_NAME + ".pdf".len());
        assert!(!pdf_name("KRS", "a/b\\c").contains(['/', '\\']));
    }

    #[test]
    fn only_a_pdf_passes() {
        assert!(is_pdf(b"%PDF-1.7\n..."));
        for body in [&b""[..], b"{\"error\":1}", b"<html></html>", b" %PDF"] {
            assert!(!is_pdf(body), "{body:?}");
        }
    }

    #[test]
    fn writing_replaces_the_file_and_leaves_nothing_behind() {
        let dir = std::env::temp_dir().join(format!("xarx-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.pdf");
        write(&path, b"%PDF old").unwrap();
        write(&path, b"%PDF new").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"%PDF new");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        assert!(write(&dir.join("missing").join("a.pdf"), b"x").is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
