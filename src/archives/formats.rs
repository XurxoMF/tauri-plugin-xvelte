//! Adapts the three archive encodings to a shared entry visitor and writer.

use std::io::{self, BufReader, Read, Write};

use cap_std::fs::File;
use flate2::{Compression, GzBuilder, read::MultiGzDecoder};
use zip::{CompressionMethod, ZipArchive, ZipWriter, result::ZipError, write::SimpleFileOptions};

use crate::{ArchiveEntry, ArchiveEntryKind, ArchiveFormat, Error, Result};

use super::{MAX_ENTRIES, paths::entry_path};

fn invalid(error: impl std::fmt::Display) -> Error {
    Error::InvalidArchive(error.to_string())
}

impl From<ZipError> for Error {
    fn from(error: ZipError) -> Self {
        match error {
            ZipError::Io(error) => Self::Io(error),
            _ => invalid(error),
        }
    }
}

type Visitor<'a> = dyn FnMut(ArchiveEntry, Option<&mut dyn Read>) -> Result<()> + 'a;

/// Visits metadata for every entry, opening decoded contents only when requested.
pub(super) fn visit(
    file: File,
    format: ArchiveFormat,
    needs_data: impl Fn(&str) -> bool,
    visitor: &mut Visitor<'_>,
) -> Result<()> {
    match format {
        ArchiveFormat::Zip => {
            let mut archive = ZipArchive::new(BufReader::new(file))?;
            if archive.len() > MAX_ENTRIES {
                return Err(Error::ArchiveLimit);
            }
            if archive.has_duplicate_names() {
                return Err(invalid("duplicate ZIP entries"));
            }
            for index in 0..archive.len() {
                let item = archive.by_index_raw(index)?;
                let path = entry_path(&item.name()?)?;
                let kind = if item.is_symlink() || item.encrypted() {
                    ArchiveEntryKind::Unsupported
                } else if item.is_dir() {
                    ArchiveEntryKind::Directory
                } else if item.is_file()
                    && matches!(
                        item.compression(),
                        CompressionMethod::Stored | CompressionMethod::Deflated
                    )
                    && matches!(
                        item.unix_mode().unwrap_or_default() & 0o170000,
                        0 | 0o100000
                    )
                {
                    ArchiveEntryKind::File
                } else {
                    ArchiveEntryKind::Unsupported
                };
                let entry = ArchiveEntry {
                    path,
                    kind,
                    size: Some(item.size()),
                    compressed_size: Some(item.compressed_size()),
                };
                drop(item);
                if kind == ArchiveEntryKind::File && needs_data(&entry.path) {
                    visitor(entry, Some(&mut archive.by_index(index)?))?;
                } else {
                    visitor(entry, None)?;
                }
            }
        }
        ArchiveFormat::Tar => {
            if file.metadata()?.len() < 512 {
                return Err(invalid("missing TAR header"));
            }
            let mut archive = tar::Archive::new(BufReader::new(file));
            for (index, item) in archive.entries_with_seek().map_err(invalid)?.enumerate() {
                if index >= MAX_ENTRIES {
                    return Err(Error::ArchiveLimit);
                }
                let mut item = item.map_err(invalid)?;
                let name = item.path_bytes();
                let path = entry_path(std::str::from_utf8(&name).map_err(invalid)?)?;
                let entry_type = item.header().entry_type();
                let kind = if entry_type.is_file() || entry_type.is_contiguous() {
                    ArchiveEntryKind::File
                } else if entry_type.is_dir() {
                    ArchiveEntryKind::Directory
                } else {
                    ArchiveEntryKind::Unsupported
                };
                let read = kind == ArchiveEntryKind::File && needs_data(&path);
                let entry = ArchiveEntry {
                    path,
                    kind,
                    size: Some(item.size()),
                    compressed_size: None,
                };
                visitor(entry, read.then_some(&mut item as &mut dyn Read))?;
            }
        }
        ArchiveFormat::Gz => {
            let compressed_size = file.metadata()?.len();
            let mut decoder = MultiGzDecoder::new(BufReader::new(file));
            let header = decoder
                .header()
                .ok_or_else(|| invalid("missing GZIP header"))?;
            // GZIP names are optional, so unnamed streams always extract as "data".
            let path = match header.filename() {
                Some(name) => entry_path(std::str::from_utf8(name).map_err(invalid)?)?,
                None => "data".into(),
            };
            if path.is_empty() || path.contains('/') {
                return Err(Error::InvalidPath);
            }
            let read = needs_data(&path);
            visitor(
                ArchiveEntry {
                    path,
                    kind: ArchiveEntryKind::File,
                    // Concatenated streams and ISIZE wrapping prevent a cheap total.
                    size: None,
                    compressed_size: Some(compressed_size),
                },
                read.then_some(&mut decoder as &mut dyn Read),
            )?;
        }
    }
    Ok(())
}

pub(super) fn gzip(output: &mut File, name: &str, input: &mut dyn Read) -> Result<()> {
    let mut encoder = GzBuilder::new()
        .filename(name.as_bytes())
        .write(output, Compression::default());
    io::copy(input, &mut encoder)?;
    encoder.finish()?.flush()?;
    Ok(())
}

pub(super) enum ContainerWriter<'a> {
    Zip(Box<ZipWriter<&'a mut File>>),
    Tar(tar::Builder<&'a mut File>),
}

impl<'a> ContainerWriter<'a> {
    pub(super) fn new(output: &'a mut File, format: ArchiveFormat) -> Result<Self> {
        match format {
            ArchiveFormat::Zip => Ok(Self::Zip(Box::new(ZipWriter::new(output)))),
            ArchiveFormat::Tar => Ok(Self::Tar(tar::Builder::new(output))),
            ArchiveFormat::Gz => Err(Error::InvalidInput("GZIP expects one regular file")),
        }
    }

    pub(super) fn append(&mut self, path: &str, input: Option<(&mut dyn Read, u64)>) -> Result<()> {
        match (self, input) {
            (Self::Zip(zip), Some((input, size))) => {
                zip.start_file(
                    path,
                    SimpleFileOptions::default()
                        .compression_method(CompressionMethod::Deflated)
                        .large_file(size >= u64::from(u32::MAX)),
                )?;
                io::copy(input, zip)?;
            }
            (Self::Zip(zip), None) => zip.add_directory(path, SimpleFileOptions::default())?,
            (Self::Tar(tar), input) => {
                let mut header = tar::Header::new_gnu();
                if let Some((input, size)) = input {
                    header.set_entry_type(tar::EntryType::Regular);
                    header.set_mode(0o600);
                    header.set_size(size);
                    tar.append_data(&mut header, path, input)?;
                } else {
                    header.set_entry_type(tar::EntryType::Directory);
                    header.set_mode(0o700);
                    header.set_size(0);
                    tar.append_data(&mut header, path, io::empty())?;
                }
            }
        }
        Ok(())
    }

    pub(super) fn finish(self) -> Result<()> {
        match self {
            Self::Zip(zip) => zip.finish()?.flush()?,
            Self::Tar(tar) => tar.into_inner()?.flush()?,
        }
        Ok(())
    }
}
