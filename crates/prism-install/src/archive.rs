// Copyright (C) 2026 Murat Özçelik <mozcelik14>
// SPDX-License-Identifier: GPL-3.0-only

use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Component, Path, PathBuf};
use thiserror::Error;

/// Maximum number of entries allowed in a single extracted archive.
pub const MAX_ARCHIVE_ENTRIES: usize = 10_000;
/// Maximum uncompressed size allowed for any single archive entry (512 MiB).
pub const MAX_ENTRY_BYTES: u64 = 512 * 1024 * 1024;
/// Maximum total uncompressed size allowed across an entire archive (2 GiB).
pub const MAX_TOTAL_BYTES: u64 = 2 * 1024 * 1024 * 1024;

#[derive(Debug, Error)]
pub enum ArchiveError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Zip archive error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("Security violation: Path traversal detected in archive entry '{0}'")]
    PathTraversal(String),

    #[error("Security violation: Absolute path detected in archive entry '{0}'")]
    AbsolutePath(String),

    #[error("Security violation: Symlink target '{target}' escapes destination '{dest}'")]
    SymlinkEscape { target: String, dest: String },

    #[error(
        "Security violation: Archive exceeded maximum uncompressed size limit ({limit} bytes)"
    )]
    SizeLimitExceeded { limit: u64 },

    #[error("Security violation: Archive exceeded maximum entry count ({0})")]
    TooManyEntries(usize),

    #[error("Security violation: Unsupported archive entry type for '{0}'")]
    UnsupportedEntryType(String),

    #[error("Unsupported archive format: {0}")]
    UnsupportedFormat(String),
}

/// Safely validates that a relative archive entry path does not escape the destination root.
pub fn sanitize_entry_path(dest_root: &Path, entry_path: &Path) -> Result<PathBuf, ArchiveError> {
    for component in entry_path.components() {
        match component {
            Component::Normal(_) => {}
            Component::CurDir => {}
            Component::ParentDir => {
                return Err(ArchiveError::PathTraversal(
                    entry_path.display().to_string(),
                ));
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(ArchiveError::AbsolutePath(entry_path.display().to_string()));
            }
        }
    }

    let resolved = dest_root.join(entry_path);
    Ok(resolved)
}

fn copy_bounded<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    total_remaining: &mut u64,
    max_entry_bytes: u64,
    max_total_bytes: u64,
) -> Result<(), ArchiveError> {
    let entry_cap = (*total_remaining).min(max_entry_bytes);
    let mut limited = reader.take(entry_cap.saturating_add(1));
    let copied = std::io::copy(&mut limited, writer)?;
    if copied > max_entry_bytes {
        return Err(ArchiveError::SizeLimitExceeded {
            limit: max_entry_bytes,
        });
    }
    if copied > *total_remaining {
        return Err(ArchiveError::SizeLimitExceeded {
            limit: max_total_bytes,
        });
    }
    *total_remaining -= copied;
    Ok(())
}

/// Safely extracts a `.zip` archive into `destination_dir`.
pub fn extract_zip(archive_bytes: &[u8], destination_dir: &Path) -> Result<(), ArchiveError> {
    extract_zip_with_limits(
        archive_bytes,
        destination_dir,
        MAX_ARCHIVE_ENTRIES,
        MAX_ENTRY_BYTES,
        MAX_TOTAL_BYTES,
    )
}

fn extract_zip_with_limits(
    archive_bytes: &[u8],
    destination_dir: &Path,
    max_entries: usize,
    max_entry_bytes: u64,
    max_total_bytes: u64,
) -> Result<(), ArchiveError> {
    let reader = Cursor::new(archive_bytes);
    let mut zip = zip::ZipArchive::new(reader)?;
    if zip.len() > max_entries {
        return Err(ArchiveError::TooManyEntries(max_entries));
    }

    let mut total_remaining = max_total_bytes;

    for i in 0..zip.len() {
        let mut file = zip.by_index(i)?;
        if file.size() > max_entry_bytes {
            return Err(ArchiveError::SizeLimitExceeded {
                limit: max_entry_bytes,
            });
        }
        let enclosed = file
            .enclosed_name()
            .ok_or_else(|| ArchiveError::PathTraversal(file.name().to_string()))?;

        let outpath = sanitize_entry_path(destination_dir, &enclosed)?;

        if file.is_dir() {
            fs::create_dir_all(&outpath)?;
        } else {
            if let Some(parent) = outpath.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut outfile = fs::File::create(&outpath)?;
            copy_bounded(
                &mut file,
                &mut outfile,
                &mut total_remaining,
                max_entry_bytes,
                max_total_bytes,
            )?;

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Some(mode) = file.unix_mode() {
                    fs::set_permissions(&outpath, fs::Permissions::from_mode(mode))?;
                }
            }
        }
    }

    Ok(())
}

/// Safely extracts a `.tar.gz` archive into `destination_dir`.
pub fn extract_tar_gz(archive_bytes: &[u8], destination_dir: &Path) -> Result<(), ArchiveError> {
    extract_tar_gz_with_limits(
        archive_bytes,
        destination_dir,
        MAX_ARCHIVE_ENTRIES,
        MAX_ENTRY_BYTES,
        MAX_TOTAL_BYTES,
    )
}

fn extract_tar_gz_with_limits(
    archive_bytes: &[u8],
    destination_dir: &Path,
    max_entries: usize,
    max_entry_bytes: u64,
    max_total_bytes: u64,
) -> Result<(), ArchiveError> {
    let cursor = Cursor::new(archive_bytes);
    let gz = flate2::read::GzDecoder::new(cursor);
    let mut archive = tar::Archive::new(gz);
    let mut total_remaining = max_total_bytes;
    let mut entry_count = 0usize;
    #[cfg(unix)]
    let norm_dest = normalize_path(destination_dir);

    for entry_res in archive.entries()? {
        entry_count += 1;
        if entry_count > max_entries {
            return Err(ArchiveError::TooManyEntries(max_entries));
        }

        let mut entry = entry_res?;
        let path = entry.path()?.into_owned();
        let entry_type = entry.header().entry_type();

        let outpath = sanitize_entry_path(destination_dir, &path)?;

        if entry_type.is_dir() {
            fs::create_dir_all(&outpath)?;
        } else if entry_type.is_hard_link()
            || entry_type.is_block_special()
            || entry_type.is_character_special()
            || entry_type.is_fifo()
        {
            return Err(ArchiveError::UnsupportedEntryType(
                path.display().to_string(),
            ));
        } else if entry_type.is_symlink() {
            #[cfg(unix)]
            {
                if let Some(target) = entry.link_name()? {
                    // Validate symlink does not escape destination_dir
                    let symlink_dest = if target.is_absolute() {
                        return Err(ArchiveError::AbsolutePath(target.display().to_string()));
                    } else if let Some(parent) = outpath.parent() {
                        parent.join(&target)
                    } else {
                        outpath.join(&target)
                    };

                    // Check normalized path against normalized destination
                    let normalized = normalize_path(&symlink_dest);
                    if !normalized.starts_with(&norm_dest) {
                        return Err(ArchiveError::SymlinkEscape {
                            target: target.display().to_string(),
                            dest: destination_dir.display().to_string(),
                        });
                    }

                    if let Some(parent) = outpath.parent() {
                        fs::create_dir_all(parent)?;
                    }
                    let _ = fs::remove_file(&outpath);
                    std::os::unix::fs::symlink(&target, &outpath)?;
                }
            }
        } else {
            if let Some(parent) = outpath.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut outfile = fs::File::create(&outpath)?;
            copy_bounded(
                &mut entry,
                &mut outfile,
                &mut total_remaining,
                max_entry_bytes,
                max_total_bytes,
            )?;

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Ok(mode) = entry.header().mode() {
                    fs::set_permissions(&outpath, fs::Permissions::from_mode(mode))?;
                }
            }
        }
    }

    Ok(())
}

/// Extracts an archive automatically detecting format from filename or content.
pub fn extract_archive(
    filename: &str,
    archive_bytes: &[u8],
    destination_dir: &Path,
) -> Result<(), ArchiveError> {
    fs::create_dir_all(destination_dir)?;

    if filename.ends_with(".tar.gz") || filename.ends_with(".tgz") {
        extract_tar_gz(archive_bytes, destination_dir)
    } else if filename.ends_with(".zip") {
        extract_zip(archive_bytes, destination_dir)
    } else {
        // Try gzip magic bytes (0x1f, 0x8b)
        if archive_bytes.len() >= 2 && archive_bytes[0] == 0x1f && archive_bytes[1] == 0x8b {
            extract_tar_gz(archive_bytes, destination_dir)
        } else if archive_bytes.len() >= 4 && &archive_bytes[0..4] == b"PK\x03\x04" {
            extract_zip(archive_bytes, destination_dir)
        } else {
            Err(ArchiveError::UnsupportedFormat(filename.to_string()))
        }
    }
}

#[cfg(unix)]
fn normalize_path(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::ParentDir => {
                normalized.pop();
            }
            Component::CurDir => {}
            _ => normalized.push(comp),
        }
    }
    normalized
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::GzEncoder;
    use flate2::Compression;

    fn temp_test_dir(tag: &str) -> PathBuf {
        let id = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!("prism-archive-test-{tag}-{id}"))
    }

    #[test]
    fn test_sanitize_entry_path_rejects_traversal() {
        let dest = Path::new("/tmp/prism-dest");
        assert!(sanitize_entry_path(dest, Path::new("../evil.txt")).is_err());
        assert!(sanitize_entry_path(dest, Path::new("sub/../../evil.txt")).is_err());
        assert!(sanitize_entry_path(dest, Path::new("/absolute/path")).is_err());
        assert!(sanitize_entry_path(dest, Path::new("safe/sub/file.txt")).is_ok());
    }

    #[test]
    fn test_zip_slip_rejected() {
        let mut buf = Vec::new();
        {
            let mut writer = zip::ZipWriter::new(Cursor::new(&mut buf));
            let opts = zip::write::SimpleFileOptions::default();
            writer.start_file("../../escape.txt", opts).unwrap();
            writer.write_all(b"evil").unwrap();
            writer.finish().unwrap();
        }
        let dest = temp_test_dir("zip-slip");
        let res = extract_zip(&buf, &dest);
        assert!(matches!(res, Err(ArchiveError::PathTraversal(_))));
        let _ = fs::remove_dir_all(&dest);
    }

    #[test]
    fn test_zip_size_limit_rejected() {
        let mut buf = Vec::new();
        {
            let mut writer = zip::ZipWriter::new(Cursor::new(&mut buf));
            let opts = zip::write::SimpleFileOptions::default();
            writer.start_file("big.bin", opts).unwrap();
            writer.write_all(&[b'A'; 2048]).unwrap();
            writer.finish().unwrap();
        }
        let dest = temp_test_dir("zip-bomb");
        let res = extract_zip_with_limits(&buf, &dest, 100, 1024, 4096);
        assert!(matches!(res, Err(ArchiveError::SizeLimitExceeded { .. })));
        let _ = fs::remove_dir_all(&dest);
    }

    #[test]
    fn test_tar_symlink_escape_and_size_limit_rejected() {
        // 1. Symlink escape
        let mut tar_gz = Vec::new();
        {
            let enc = GzEncoder::new(&mut tar_gz, Compression::default());
            let mut builder = tar::Builder::new(enc);
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(tar::EntryType::Symlink);
            header.set_size(0);
            header.set_cksum();
            builder
                .append_link(&mut header, "sub/evil_link", "../../outside")
                .unwrap();
            builder.finish().unwrap();
        }
        let dest = temp_test_dir("tar-symlink");
        let res = extract_tar_gz(&tar_gz, &dest);
        assert!(matches!(res, Err(ArchiveError::SymlinkEscape { .. })));
        let _ = fs::remove_dir_all(&dest);

        // 2. Hardlink rejected
        let mut hardlink_gz = Vec::new();
        {
            let enc = GzEncoder::new(&mut hardlink_gz, Compression::default());
            let mut builder = tar::Builder::new(enc);
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(tar::EntryType::Link);
            header.set_size(0);
            header.set_cksum();
            builder
                .append_link(&mut header, "hard", "/etc/passwd")
                .unwrap();
            builder.finish().unwrap();
        }
        let dest2 = temp_test_dir("tar-hardlink");
        let res2 = extract_tar_gz(&hardlink_gz, &dest2);
        assert!(matches!(res2, Err(ArchiveError::UnsupportedEntryType(_))));
        let _ = fs::remove_dir_all(&dest2);

        // 3. Decompression size limit
        let mut big_gz = Vec::new();
        {
            let enc = GzEncoder::new(&mut big_gz, Compression::default());
            let mut builder = tar::Builder::new(enc);
            let payload = vec![b'Z'; 4096];
            let mut header = tar::Header::new_gnu();
            header.set_size(payload.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            builder
                .append_data(&mut header, "big.bin", &payload[..])
                .unwrap();
            builder.finish().unwrap();
        }
        let dest3 = temp_test_dir("tar-bomb");
        let res3 = extract_tar_gz_with_limits(&big_gz, &dest3, 100, 1024, 4096);
        assert!(matches!(res3, Err(ArchiveError::SizeLimitExceeded { .. })));
        let _ = fs::remove_dir_all(&dest3);
    }
}
