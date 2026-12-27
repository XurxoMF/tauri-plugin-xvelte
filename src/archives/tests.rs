use std::{fs, io::Write};

use tempfile::tempdir;
use zip::{ZipWriter, write::SimpleFileOptions};

use super::*;
use crate::ArchiveSource;

const OPEN: fn(&Path) -> bool = |_| true;

fn source(path: &Path) -> ArchiveSource {
    ArchiveSource {
        path: path.into(),
        entry_path: None,
    }
}

fn inspect(format: ArchiveFormat, path: &Path) -> Vec<ArchiveEntry> {
    list(
        ListArchiveRequest {
            format,
            path: path.into(),
        },
        OPEN,
    )
    .unwrap()
}

fn extraction(format: ArchiveFormat, path: &Path, destination: &Path) -> ExtractArchiveRequest {
    ExtractArchiveRequest {
        format,
        path: path.into(),
        destination: destination.into(),
        entries: None,
    }
}

#[test]
fn zip_and_tar_round_trip_with_custom_extensions_and_selective_extraction() {
    for format in [ArchiveFormat::Zip, ArchiveFormat::Tar] {
        let temp = tempdir().unwrap();
        let tree = temp.path().join("tree");
        fs::create_dir_all(tree.join("empty")).unwrap();
        fs::write(tree.join("é.txt"), b"keep").unwrap();
        fs::write(tree.join("other.txt"), b"skip").unwrap();
        let archive = temp.path().join("backup.custom");
        create(
            CreateArchiveRequest {
                format,
                path: archive.clone(),
                sources: vec![source(&tree)],
            },
            OPEN,
            OPEN,
        )
        .unwrap();

        let entries = inspect(format, &archive);
        assert!(
            entries.iter().any(
                |entry| entry.path == "tree/empty" && entry.kind == ArchiveEntryKind::Directory
            )
        );
        assert!(
            entries
                .iter()
                .any(|entry| entry.path == "tree/é.txt" && entry.size == Some(4))
        );

        let selected = temp.path().join("selected");
        let mut request = extraction(format, &archive, &selected);
        request.entries = Some(vec!["tree/é.txt".into()]);
        extract(request, OPEN, OPEN).unwrap();
        assert_eq!(fs::read(selected.join("tree/é.txt")).unwrap(), b"keep");
        assert!(!selected.join("tree/other.txt").exists());
        assert!(!selected.join("tree/empty").exists());

        let all = temp.path().join("all");
        extract(extraction(format, &archive, &all), OPEN, OPEN).unwrap();
        assert!(all.join("tree/empty").is_dir());
        assert_eq!(fs::read(all.join("tree/other.txt")).unwrap(), b"skip");
    }
}

#[test]
fn tar_and_gzip_can_be_composed_with_explicit_formats() {
    let temp = tempdir().unwrap();
    let original = temp.path().join("source.txt");
    fs::write(&original, b"hello").unwrap();
    let tar = temp.path().join("archive.tar");
    create(
        CreateArchiveRequest {
            format: ArchiveFormat::Tar,
            path: tar.clone(),
            sources: vec![source(&original)],
        },
        OPEN,
        OPEN,
    )
    .unwrap();
    let gzip = temp.path().join("archive.tar.gz");
    create(
        CreateArchiveRequest {
            format: ArchiveFormat::Gz,
            path: gzip.clone(),
            sources: vec![source(&tar)],
        },
        OPEN,
        OPEN,
    )
    .unwrap();

    let entries = inspect(ArchiveFormat::Gz, &gzip);
    assert_eq!(entries[0].path, "archive.tar");
    assert_eq!(entries[0].size, None);
    let unzipped = temp.path().join("unzipped");
    extract(extraction(ArchiveFormat::Gz, &gzip, &unzipped), OPEN, OPEN).unwrap();
    let unpacked = temp.path().join("unpacked");
    extract(
        extraction(ArchiveFormat::Tar, &unzipped.join("archive.tar"), &unpacked),
        OPEN,
        OPEN,
    )
    .unwrap();
    assert_eq!(fs::read(unpacked.join("source.txt")).unwrap(), b"hello");
}

#[test]
fn creation_checks_every_source_and_preserves_existing_archives() {
    let temp = tempdir().unwrap();
    let source_dir = temp.path().join("source");
    fs::create_dir(&source_dir).unwrap();
    let private = source_dir.join("private.txt");
    fs::write(&private, b"secret").unwrap();
    let archive = temp.path().join("archive.zip");
    let request = || CreateArchiveRequest {
        format: ArchiveFormat::Zip,
        path: archive.clone(),
        sources: vec![source(&source_dir)],
    };
    assert!(matches!(
        create(request(), |path| !path.ends_with("private.txt"), OPEN),
        Err(Error::ScopeDenied)
    ));
    assert!(!archive.exists());
    fs::write(&archive, b"previous contents").unwrap();
    assert_eq!(
        create(request(), OPEN, OPEN).unwrap_err().code(),
        "already_exists"
    );
    assert_eq!(fs::read(&archive).unwrap(), b"previous contents");
    assert!(matches!(
        create(request(), OPEN, |_| false),
        Err(Error::ScopeDenied)
    ));
}

#[test]
fn selection_and_output_scope_fail_without_leaving_partial_extraction() {
    let temp = tempdir().unwrap();
    let source_path = temp.path().join("source");
    fs::write(&source_path, b"data").unwrap();
    let archive = temp.path().join("backup.tar");
    create(
        CreateArchiveRequest {
            format: ArchiveFormat::Tar,
            path: archive.clone(),
            sources: vec![source(&source_path)],
        },
        OPEN,
        OPEN,
    )
    .unwrap();
    let dest = temp.path().join("dest");
    let request = || extraction(ArchiveFormat::Tar, &archive, &dest);
    assert!(matches!(
        extract(request(), |_| false, OPEN),
        Err(Error::ScopeDenied)
    ));
    assert!(matches!(
        extract(request(), OPEN, |path| !path.ends_with("source")),
        Err(Error::ScopeDenied)
    ));
    assert!(!dest.exists());
    for (entries, code) in [
        (vec![], "invalid_input"),
        (vec!["source".into(), "missing".into()], "entry_not_found"),
    ] {
        let mut selected = request();
        selected.entries = Some(entries);
        assert_eq!(extract(selected, OPEN, OPEN).unwrap_err().code(), code);
        assert!(!dest.exists());
    }
    fs::create_dir(&dest).unwrap();
    assert_eq!(
        extract(request(), OPEN, OPEN).unwrap_err().code(),
        "already_exists"
    );
    assert!(dest.is_dir());
}

#[test]
fn rejects_unsafe_paths_and_never_extracts_archive_links() {
    for path in [
        "../outside",
        "/absolute",
        "C:/file",
        "dir\\file",
        "dir/../out",
        "dir/NUL.txt",
        "dir/trailing.",
    ] {
        assert!(entry_path(path).is_err(), "{path}");
    }

    let temp = tempdir().unwrap();
    let archive = temp.path().join("links.zip");
    let mut zip = ZipWriter::new(fs::File::create(&archive).unwrap());
    zip.add_symlink("link", "../outside", SimpleFileOptions::default())
        .unwrap();
    zip.finish().unwrap();
    assert_eq!(
        inspect(ArchiveFormat::Zip, &archive)[0].kind,
        ArchiveEntryKind::Unsupported
    );
    let dest = temp.path().join("dest");
    assert!(matches!(
        extract(extraction(ArchiveFormat::Zip, &archive, &dest), OPEN, OPEN),
        Err(Error::InvalidArchive(_))
    ));
    assert!(!dest.exists());
    assert!(!temp.path().join("outside").exists());
}

#[test]
fn truncated_gzip_cleanup_and_unnamed_stream_metadata() {
    let temp = tempdir().unwrap();
    let archive = temp.path().join("compressed");
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(b"hello world").unwrap();
    let mut bytes = encoder.finish().unwrap();
    fs::write(&archive, &bytes).unwrap();
    let entries = inspect(ArchiveFormat::Gz, &archive);
    assert_eq!(entries[0].path, "data");
    bytes.pop();
    fs::write(&archive, &bytes).unwrap();
    let dest = temp.path().join("dest");
    assert!(extract(extraction(ArchiveFormat::Gz, &archive, &dest), OPEN, OPEN).is_err());
    assert!(!dest.exists());
}

#[test]
fn gzip_rejects_multiple_sources_and_directory_sources() {
    let temp = tempdir().unwrap();
    let archive = temp.path().join("backup.gz");
    let folder = temp.path().join("folder");
    let file = temp.path().join("file");
    fs::create_dir(&folder).unwrap();
    fs::write(&file, b"data").unwrap();
    for sources in [vec![source(&folder)], vec![source(&file), source(&file)]] {
        assert!(
            create(
                CreateArchiveRequest {
                    format: ArchiveFormat::Gz,
                    path: archive.clone(),
                    sources
                },
                OPEN,
                OPEN
            )
            .is_err()
        );
    }
    assert!(!archive.exists());
}

#[cfg(unix)]
#[test]
fn source_tree_never_follows_a_symlink() {
    let temp = tempdir().unwrap();
    let tree = temp.path().join("tree");
    fs::create_dir(&tree).unwrap();
    let secret = temp.path().join("secret");
    fs::write(&secret, b"private").unwrap();
    std::os::unix::fs::symlink(&secret, tree.join("link")).unwrap();
    let archive = temp.path().join("archive.tar");
    assert!(matches!(
        create(
            CreateArchiveRequest {
                format: ArchiveFormat::Tar,
                path: archive.clone(),
                sources: vec![source(&tree)],
            },
            OPEN,
            OPEN
        ),
        Err(Error::InvalidPath)
    ));
    assert!(!archive.exists());
}
