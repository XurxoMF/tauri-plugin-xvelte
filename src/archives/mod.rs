//! Implements archive operations independently of Tauri and applies one path policy
//! to every source and destination, including entries discovered inside directories.

use std::{
    collections::HashSet,
    ffi::OsStr,
    io::{self, Read},
    path::Path,
};

use cap_fs_ext::DirExt;
use cap_std::fs::Dir;

use crate::{
    ArchiveEntry, ArchiveEntryKind, ArchiveFormat, CreateArchiveRequest, Error,
    ExtractArchiveRequest, ListArchiveRequest, Result,
};

mod formats;
mod paths;

use formats::{ContainerWriter, gzip, visit};
use paths::{Location, check_scope, create_dir, create_file, entry_path, read_file};

const MAX_ENTRIES: usize = 100_000;
const MAX_BYTES: u64 = 64 * 1024 * 1024 * 1024;
const MAX_PATH_BYTES: usize = 16 * 1024 * 1024;

#[derive(Default)]
struct EntryNames {
    paths: HashSet<String>,
    bytes: usize,
}

impl EntryNames {
    /// Tracks duplicates and limits metadata independently of compressed data size.
    fn insert(&mut self, path: &str) -> Result<()> {
        self.bytes += path.len();
        if self.paths.len() >= MAX_ENTRIES || self.bytes > MAX_PATH_BYTES {
            return Err(Error::ArchiveLimit);
        }
        if !self.paths.insert(path.to_owned()) {
            return Err(Error::AlreadyExists);
        }
        Ok(())
    }
}

pub(crate) fn list(
    request: ListArchiveRequest,
    read_allowed: impl Fn(&Path) -> bool,
) -> Result<Vec<ArchiveEntry>> {
    let source = Location::authorize(&request.path, &read_allowed)?;
    let source_file = source.read_file()?;
    let mut entries = Vec::new();
    let mut names = EntryNames::default();
    visit(source_file, request.format, |_| false, &mut |entry, _| {
        if record_entry(&entry, &mut names)? {
            entries.push(entry);
        }
        Ok(())
    })?;
    Ok(entries)
}

/// Ignores the conventional TAR root directory marker and rejects other empty names.
fn record_entry(entry: &ArchiveEntry, names: &mut EntryNames) -> Result<bool> {
    if entry.path.is_empty() {
        return match entry.kind {
            ArchiveEntryKind::Directory => Ok(false),
            _ => Err(Error::InvalidPath),
        };
    }
    names.insert(&entry.path)?;
    Ok(true)
}

pub(crate) fn create(
    request: CreateArchiveRequest,
    read_allowed: impl Fn(&Path) -> bool,
    write_allowed: impl Fn(&Path) -> bool,
) -> Result<()> {
    if request.sources.is_empty() {
        return Err(Error::InvalidInput("Select at least one source"));
    }
    if request.sources.len() > MAX_ENTRIES {
        return Err(Error::ArchiveLimit);
    }
    let destination = Location::authorize(&request.path, &write_allowed)?;
    let mut sources = Vec::new();
    for source in request.sources {
        let location = Location::authorize(&source.path, &read_allowed)?;
        if destination.path.starts_with(&location.path) {
            return Err(Error::InvalidInput(
                "The archive cannot be created inside its source",
            ));
        }
        let name = match source.entry_path {
            Some(name) => entry_path(&name)?,
            None => entry_path(location.name.to_str().ok_or(Error::InvalidPath)?)?,
        };
        if name.is_empty() {
            return Err(Error::InvalidPath);
        }
        sources.push((location, source.path, name));
    }

    if let ArchiveFormat::Gz = request.format {
        let [(source, _, name)] = sources.as_slice() else {
            return Err(Error::InvalidInput("GZIP expects one regular file"));
        };
        if name.contains('/') {
            return Err(Error::InvalidInput("A GZIP entry name must be a basename"));
        }
        let file = source.read_file()?;
        let size = file.metadata()?.len();
        if size > MAX_BYTES {
            return Err(Error::ArchiveLimit);
        }
        return write_new_archive(&destination, |output| {
            let mut input = file.take(size + 1);
            gzip(output, name, &mut input)?;
            verify_source_size(&input)
        });
    }

    write_new_archive(&destination, |output| {
        let mut writer = ContainerWriter::new(output, request.format)?;
        let mut tree = SourceTree {
            writer: &mut writer,
            allowed: &read_allowed,
            names: EntryNames::default(),
            bytes_left: MAX_BYTES,
        };
        for (location, requested, name) in sources {
            tree.append(
                &location.parent,
                &location.name,
                &location.path,
                &requested,
                &name,
            )?;
        }
        writer.finish()
    })
}

fn write_new_archive(
    location: &Location,
    write: impl FnOnce(&mut cap_std::fs::File) -> Result<()>,
) -> Result<()> {
    let mut file = create_file(&location.parent, &location.name)?;
    let result = write(&mut file);
    drop(file);
    if result.is_err() {
        let _ = location.parent.remove_file(&location.name);
    }
    result
}

fn verify_source_size(input: &io::Take<cap_std::fs::File>) -> Result<()> {
    if input.limit() != 1 {
        return Err(Error::InvalidInput(
            "The source changed size while being archived",
        ));
    }
    Ok(())
}

struct SourceTree<'writer, 'file> {
    writer: &'writer mut ContainerWriter<'file>,
    allowed: &'writer dyn Fn(&Path) -> bool,
    names: EntryNames,
    bytes_left: u64,
}

impl SourceTree<'_, '_> {
    fn append(
        &mut self,
        parent: &Dir,
        name: &OsStr,
        resolved: &Path,
        requested: &Path,
        entry: &str,
    ) -> Result<()> {
        check_scope(requested, self.allowed)?;
        check_scope(resolved, self.allowed)?;
        self.names.insert(entry)?;
        if parent.symlink_metadata(name)?.is_dir() {
            let dir = parent.open_dir_nofollow(name)?;
            self.writer.append(entry, None)?;
            for child in dir.entries()? {
                let child = child?.file_name();
                let child_name = child.to_str().ok_or(Error::InvalidPath)?;
                let child_entry = entry_path(&format!("{entry}/{child_name}"))?;
                self.append(
                    &dir,
                    &child,
                    &resolved.join(&child),
                    &requested.join(&child),
                    &child_entry,
                )?;
            }
        } else {
            let file = read_file(parent, name)?;
            let size = file.metadata()?.len();
            self.bytes_left = self
                .bytes_left
                .checked_sub(size)
                .ok_or(Error::ArchiveLimit)?;
            let mut input = file.take(size + 1);
            self.writer.append(entry, Some((&mut input, size)))?;
            verify_source_size(&input)?;
        }
        Ok(())
    }
}

pub(crate) fn extract(
    request: ExtractArchiveRequest,
    read_allowed: impl Fn(&Path) -> bool,
    write_allowed: impl Fn(&Path) -> bool,
) -> Result<()> {
    let selection = selection(request.entries)?;
    let source = Location::authorize(&request.path, &read_allowed)?.read_file()?;
    let destination = Location::authorize(&request.destination, &write_allowed)?;
    create_dir(&destination.parent, &destination.name)?;
    let root = destination.parent.open_dir_nofollow(&destination.name)?;
    let mut names = EntryNames::default();
    let mut bytes_left = MAX_BYTES;
    let selected = |path: &str| selection.as_ref().is_none_or(|paths| paths.contains(path));
    let result = visit(source, request.format, selected, &mut |entry, data| {
        if !record_entry(&entry, &mut names)? || !selected(&entry.path) {
            return Ok(());
        }
        let directory = entry.kind == ArchiveEntryKind::Directory;
        if entry.kind == ArchiveEntryKind::Unsupported {
            return Err(Error::InvalidArchive(
                "unsupported entry type or compression".into(),
            ));
        }
        let mut parent = root.try_clone()?;
        let mut parts = entry.path.split('/').peekable();
        let mut resolved = destination.path.clone();
        let mut requested = request.destination.clone();
        while let Some(part) = parts.next() {
            resolved.push(part);
            requested.push(part);
            check_scope(&requested, &write_allowed)?;
            check_scope(&resolved, &write_allowed)?;
            if parts.peek().is_some() || directory {
                match create_dir(&parent, OsStr::new(part)) {
                    Ok(()) => (),
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
                    Err(error) => return Err(error.into()),
                }
                parent = parent.open_dir_nofollow(part)?;
            } else {
                let reader =
                    data.ok_or_else(|| Error::InvalidArchive("missing file data".into()))?;
                if entry.size.is_some_and(|size| size > bytes_left) {
                    return Err(Error::ArchiveLimit);
                }
                let mut file = create_file(&parent, OsStr::new(part))?;
                let count =
                    io::copy(&mut reader.take(bytes_left + 1), &mut file).map_err(|error| {
                        if matches!(
                            error.kind(),
                            io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof
                        ) {
                            Error::InvalidArchive(error.to_string())
                        } else {
                            error.into()
                        }
                    })?;
                bytes_left = bytes_left.checked_sub(count).ok_or(Error::ArchiveLimit)?;
                if entry.size.is_some_and(|size| size != count) {
                    return Err(Error::InvalidArchive("incorrect file size".into()));
                }
                break;
            }
        }
        Ok(())
    })
    .and_then(|()| {
        if selection.is_some_and(|paths| !paths.is_subset(&names.paths)) {
            return Err(Error::EntryNotFound);
        }
        Ok(())
    });
    if result.is_err() {
        let _ = root.remove_open_dir_all();
    }
    result
}

fn selection(entries: Option<Vec<String>>) -> Result<Option<HashSet<String>>> {
    entries
        .map(|entries| {
            if entries.is_empty() {
                return Err(Error::InvalidInput(
                    "Select at least one archive entry or omit entries",
                ));
            }
            let mut names = EntryNames::default();
            for entry in entries {
                let name = entry_path(&entry)?;
                if name.is_empty() {
                    return Err(Error::InvalidPath);
                }
                names.insert(&name)?;
            }
            Ok(names.paths)
        })
        .transpose()
}

#[cfg(test)]
mod tests;
