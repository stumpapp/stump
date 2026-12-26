use std::{
	collections::{HashMap, HashSet},
	io::Cursor,
	path::Path,
};

use models::shared::format::{ProgressModel, ReaderEngine, ThumbnailCapability};
use tokio_util::sync::CancellationToken;

use crate::{
	media::{
		fixtures::{
			get_test_cbz_path, get_test_epub_path, get_test_pdf_path, get_test_rar_path,
			get_test_zip_path,
		},
		format::{
			EpubFormat, MediaFormatHandler, OpenPublication, PdfFormat,
			PublicationMetadata, PublicationOutline, PublicationResource,
			PublicationResourceData, PublicationRootInfo, PublicationSpineItem,
			PublicationTocEntry, RarFormat, SpineSearchText, ZipFormat, all_handlers,
			by_extension, capabilities_for_extension, capabilities_for_path,
			capabilities_for_path_async, detect_path, is_supported_path, kobo_extensions,
			open_publication, readium_extensions, supported_formats,
			validate_book_upload, validate_series_upload_entry,
		},
	},
	readium::{
		EpubSearchError, EpubSearchOptions, ReadiumError, ReadiumManifestGenerator,
		search::search_open_publication,
	},
};

#[test]
fn test_file_name_matching() {
	let epub = EpubFormat.descriptor();
	let pdf = PdfFormat.descriptor();
	let rar = RarFormat.descriptor();
	let zip = ZipFormat.descriptor();

	assert!(epub.matches_file_name("book.epub"));
	assert!(epub.matches_file_name("BOOK.EPUB"));
	assert!(!epub.matches_file_name(".epub"));
	assert!(!epub.matches_file_name("subdir/.epub"));
	assert!(!epub.matches_file_name("subdir\\.epub"));
	assert!(epub.matches_file_name("subdir\\book.epub"));
	assert!(!epub.matches_file_name("dir.epub/"));
	assert!(!epub.matches_file_name("dir.epub\\"));
	assert!(!epub.matches_file_name("book.epub "));
	assert!(!epub.matches_file_name("book.pdf"));

	assert!(pdf.matches_file_name("manual.pdf"));
	assert!(pdf.matches_file_name("MANUAL.PDF"));
	assert!(!pdf.matches_file_name(".pdf"));

	assert!(rar.matches_file_name("issue.cbr"));
	assert!(rar.matches_file_name("ISSUE.CBR"));
	assert!(rar.matches_file_name("archive.rar"));
	assert!(!rar.matches_file_name(".cbr"));
	assert!(rar.matches_upload_file_name("issue.cbr"));
	assert!(!rar.matches_upload_file_name("archive.rar"));

	assert!(zip.matches_file_name("issue.cbz"));
	assert!(zip.matches_file_name("ISSUE.CBZ"));
	assert!(zip.matches_file_name("archive.zip"));
	assert!(!zip.matches_file_name(".cbz"));
	assert!(zip.matches_upload_file_name("issue.cbz"));
	assert!(!zip.matches_upload_file_name("archive.zip"));
}

#[test]
fn test_registry_detects_fixtures_and_respects_priority() {
	let epub_handler = detect_path(Path::new(&get_test_epub_path())).expect("epub");
	assert_eq!(epub_handler.descriptor().id, "epub");
	assert!(epub_handler.as_publication().is_some());
	assert!(epub_handler.as_paged().is_none());

	let cbz_handler = detect_path(Path::new(&get_test_cbz_path())).expect("cbz");
	assert_eq!(cbz_handler.descriptor().id, "zip");
	assert!(cbz_handler.as_paged().is_some());
	assert!(cbz_handler.as_publication().is_none());

	let zip_handler = detect_path(Path::new(&get_test_zip_path())).expect("zip");
	assert_eq!(zip_handler.descriptor().id, "zip");

	let rar_handler = detect_path(Path::new(&get_test_rar_path())).expect("rar");
	assert_eq!(rar_handler.descriptor().id, "rar");
	assert!(rar_handler.as_paged().is_some());

	let pdf_handler = detect_path(Path::new(&get_test_pdf_path())).expect("pdf");
	assert_eq!(pdf_handler.descriptor().id, "pdf");
	assert!(pdf_handler.descriptor().capabilities.supports_native_viewer);

	assert!(!is_supported_path(Path::new("/fake/path/to/file.bin")));
	assert!(!is_supported_path(Path::new("/fake/path/to/.epub")));
	assert!(is_supported_path(Path::new("/fake/path/to/book.epub")));
}

#[test]
fn test_misnamed_archive_falls_back_to_sniffed_handler() {
	let temp = tempfile::tempdir().expect("tempdir");
	let misnamed_cbz = temp.path().join("actually_rar.cbz");
	let rar_bytes = std::fs::read(get_test_rar_path()).expect("read rar fixture");
	std::fs::write(&misnamed_cbz, rar_bytes).expect("write misnamed cbz");

	let handler = detect_path(&misnamed_cbz).expect("should recover rar handler");
	assert_eq!(handler.descriptor().id, "rar");

	// A ZIP archive renamed to `.cbr` must recover as ZipFormat, not EpubFormat.
	let misnamed_cbr = temp.path().join("actually_zip.cbr");
	std::fs::copy(get_test_zip_path(), &misnamed_cbr).expect("copy zip as cbr");
	let zip_from_cbr =
		detect_path(&misnamed_cbr).expect("should recover zip handler from .cbr");
	assert_eq!(zip_from_cbr.descriptor().id, "zip");

	// A ZIP archive without an extension must recover as ZipFormat, not EpubFormat.
	let extensionless_zip = temp.path().join("archive_without_ext");
	std::fs::copy(get_test_zip_path(), &extensionless_zip)
		.expect("copy zip without extension");
	let zip_no_ext = detect_path(&extensionless_zip)
		.expect("should recover zip handler without extension");
	assert_eq!(zip_no_ext.descriptor().id, "zip");

	// Spoofed unknown extension should NOT match archive recovery.
	let disguised_bin = temp.path().join("archive.bin");
	std::fs::copy(get_test_zip_path(), &disguised_bin).expect("copy zip");
	assert!(detect_path(&disguised_bin).is_none());

	// Real on-disk dotfiles with valid magic bytes must NEVER be treated as extensionless books.
	let dot_epub = temp.path().join(".epub");
	std::fs::copy(get_test_epub_path(), &dot_epub).expect("copy epub to .epub");
	assert!(detect_path(&dot_epub).is_none());
	assert!(!is_supported_path(&dot_epub));

	let dot_cbz = temp.path().join(".cbz");
	std::fs::copy(get_test_zip_path(), &dot_cbz).expect("copy zip to .cbz");
	assert!(detect_path(&dot_cbz).is_none());
	assert!(!is_supported_path(&dot_cbz));

	let dot_pdf = temp.path().join(".pdf");
	std::fs::copy(get_test_pdf_path(), &dot_pdf).expect("copy pdf to .pdf");
	assert!(detect_path(&dot_pdf).is_none());
	assert!(!is_supported_path(&dot_pdf));
}

#[test]
fn test_capabilities_and_format_lists() {
	let formats = supported_formats();
	assert_eq!(formats.len(), 4);

	let epub_caps = capabilities_for_extension("EPUB");
	assert_eq!(epub_caps.default_reader, Some(ReaderEngine::Reflowable));
	assert_eq!(epub_caps.progress_model, ProgressModel::Locator);
	assert_eq!(epub_caps.thumbnail, ThumbnailCapability::CoverOnly);
	assert!(!epub_caps.supports_page_analysis);
	assert!(epub_caps.supports_readium);
	assert!(epub_caps.supports_search);
	assert!(!epub_caps.supports_opds_pse);
	assert!(epub_caps.supports_kobo_sync);

	let pdf_caps = capabilities_for_extension("pdf");
	assert_eq!(pdf_caps.default_reader, Some(ReaderEngine::ImagePaged));
	assert!(pdf_caps.supports_native_viewer);
	assert!(pdf_caps.supports_page_analysis);
	assert!(pdf_caps.supports_opds_pse);
	assert!(!pdf_caps.supports_kobo_sync);

	let unknown_caps = capabilities_for_extension("unknown_ext");
	assert_eq!(unknown_caps.default_reader, None);
	assert_eq!(unknown_caps.thumbnail, ThumbnailCapability::UploadOnly);
	assert!(!unknown_caps.supports_readium);

	assert_eq!(readium_extensions(), vec!["epub"]);
	assert_eq!(kobo_extensions(), vec!["epub"]);
	assert!(by_extension("CBZ").is_some());
}

#[test]
fn test_upload_validation_via_registry() {
	let epub_bytes = std::fs::read(get_test_epub_path()).expect("read epub");
	let mut epub_reader = Cursor::new(epub_bytes.clone());
	assert!(validate_book_upload("novel.epub", &mut epub_reader).is_ok());

	let cbz_bytes = std::fs::read(get_test_cbz_path()).expect("read cbz");
	let mut cbz_reader = Cursor::new(cbz_bytes.clone());
	assert!(validate_book_upload("issue.cbz", &mut cbz_reader).is_ok());

	let rar_bytes = std::fs::read(get_test_rar_path()).expect("read rar");
	let mut cbr_reader = Cursor::new(rar_bytes.clone());
	assert!(validate_book_upload("issue.cbr", &mut cbr_reader).is_ok());

	let pdf_bytes = std::fs::read(get_test_pdf_path()).expect("read pdf");
	let mut pdf_reader = Cursor::new(pdf_bytes);
	assert!(validate_book_upload("manual.pdf", &mut pdf_reader).is_ok());

	// Raw .zip and .rar uploads must be rejected (upload allowlist is .cbz/.cbr/.epub/.pdf).
	let mut raw_zip = Cursor::new(cbz_bytes.clone());
	assert!(validate_book_upload("archive.zip", &mut raw_zip).is_err());
	assert!(validate_series_upload_entry("archive.zip", &mut &cbz_bytes[..]).is_err());

	let mut raw_rar = Cursor::new(rar_bytes.clone());
	assert!(validate_book_upload("archive.rar", &mut raw_rar).is_err());
	assert!(validate_series_upload_entry("archive.rar", &mut &rar_bytes[..]).is_err());

	// Trailing whitespace and nested dotfiles must be rejected.
	let mut trailing_ws = Cursor::new(epub_bytes.clone());
	assert!(validate_book_upload("book.epub ", &mut trailing_ws).is_err());
	assert!(validate_series_upload_entry("book.epub ", &mut &epub_bytes[..]).is_err());
	assert!(validate_series_upload_entry("subdir/.epub", &mut &epub_bytes[..]).is_err());
	assert!(
		validate_series_upload_entry("subdir/.json", &mut &b"{\"ok\":true}"[..]).is_err()
	);

	// Spoofed PNG uploaded as .cbz must fail magic-byte validation.
	let png_magic = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR";
	let mut fake_cbz = Cursor::new(png_magic);
	assert!(validate_book_upload("spoofed.cbz", &mut fake_cbz).is_err());

	// Disallowed extension must fail.
	let mut exe = Cursor::new(b"MZ\x90\x00");
	assert!(validate_book_upload("bad.exe", &mut exe).is_err());

	// Series zip sidecars allow valid PNG & JSON while rejecting malformed JSON.
	assert!(validate_series_upload_entry("cover.png", &mut &png_magic[..]).is_ok());
	assert!(
		validate_series_upload_entry("meta.json", &mut &b"{\"ok\":true}"[..]).is_ok()
	);
	assert!(
		validate_series_upload_entry("ws.json", &mut &b"   \n\t{\"ok\":true}"[..])
			.is_ok()
	);
	assert!(validate_series_upload_entry("bad.json", &mut &b"not json"[..]).is_err());
	assert!(validate_series_upload_entry("xss.json", &mut &b"{<script>"[..]).is_err());

	// Garbage after byte 128 must be rejected by full JSON validation.
	let mut trailing_garbage = String::from("{\"title\":\"");
	trailing_garbage.push_str(&"a".repeat(130));
	trailing_garbage.push_str("\"} trailing garbage");
	assert!(
		validate_series_upload_entry("series.json", &mut trailing_garbage.as_bytes())
			.is_err()
	);

	// JSON with a leading UTF-8 BOM should be accepted.
	let bom_json = b"\xEF\xBB\xBF{\"title\":\"Series\"}";
	assert!(validate_series_upload_entry("series.json", &mut &bom_json[..]).is_ok());

	// JSON where a 2-byte Cyrillic character straddles the 128-byte boundary.
	let mut split_utf8_json = String::from("{\"title\":\"");
	split_utf8_json.push_str(&"a".repeat(127 - split_utf8_json.len()));
	split_utf8_json.push_str("Я\"}");
	assert_eq!(split_utf8_json.as_bytes()[127], 0xD0);
	assert!(
		validate_series_upload_entry("series.json", &mut split_utf8_json.as_bytes())
			.is_ok()
	);
}

#[tokio::test]
async fn test_open_publication_and_capabilities_on_misnamed_epub() {
	let temp = tempfile::tempdir().expect("tempdir");
	let misnamed_zip = temp.path().join("book_renamed.zip");
	std::fs::copy(get_test_epub_path(), &misnamed_zip).expect("copy epub as zip");

	let detected = detect_path(&misnamed_zip).expect("detect misnamed epub");
	assert_eq!(detected.descriptor().id, "epub");

	let sync_caps = capabilities_for_path(&misnamed_zip);
	assert!(sync_caps.supports_readium);
	assert_eq!(sync_caps.default_reader, Some(ReaderEngine::Reflowable));

	let async_caps = capabilities_for_path_async(&misnamed_zip).await;
	assert_eq!(async_caps, sync_caps);

	let publication = open_publication(&misnamed_zip).expect("open misnamed epub");
	assert!(publication.raw_spine_len() > 0);

	// Spoofed non-EPUB bytes named `fake.epub` must return UnsupportedFormat, not EpubOpen.
	let fake_epub = temp.path().join("fake.epub");
	let png_magic = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR";
	std::fs::write(&fake_epub, png_magic).expect("write fake epub");
	let err = open_publication(&fake_epub).err().expect("expected error");
	assert!(matches!(err, ReadiumError::UnsupportedFormat(_)));
}

#[test]
fn test_registry_invariants() {
	let mut seen_extensions = HashSet::new();

	for handler in all_handlers() {
		let desc = handler.descriptor();
		let caps = desc.capabilities;

		assert_eq!(
			caps.supports_readium,
			handler.as_publication().is_some(),
			"supports_readium mismatch for {}",
			desc.id
		);
		if caps.supports_page_analysis || caps.supports_opds_pse {
			assert!(
				handler.as_paged().is_some(),
				"paged capability without PagedMediaReader for {}",
				desc.id
			);
		}
		assert!(
			caps.default_reader.is_some(),
			"missing default_reader for {}",
			desc.id
		);
		assert!(
			!desc.upload_extensions.is_empty(),
			"empty upload_extensions for {}",
			desc.id
		);
		for upload_ext in desc.upload_extensions {
			assert!(
				desc.extensions.contains(upload_ext),
				"upload extension {upload_ext} not in extensions for {}",
				desc.id
			);
		}
		for ext in desc.extensions {
			assert!(
				seen_extensions.insert(*ext),
				"duplicate registered extension: {ext}"
			);
		}
	}
}

struct MockPublication {
	title: String,
	chapters: Vec<(&'static str, &'static str, &'static str)>,
}

impl OpenPublication for MockPublication {
	fn fallback_title(&self) -> String {
		self.title.clone()
	}

	fn metadata(&mut self) -> Result<PublicationMetadata, ReadiumError> {
		Ok(PublicationMetadata {
			title: Some(self.title.clone()),
			identifier: Some("mock-id".to_string()),
			authors: vec!["Ada Lovelace".to_string()],
			number_of_pages: Some(self.chapters.len() as u32),
			reading_progression: "ltr".to_string(),
			..Default::default()
		})
	}

	fn raw_spine_len(&self) -> usize {
		self.chapters.len()
	}

	fn spine(&mut self) -> Result<Vec<PublicationSpineItem>, ReadiumError> {
		Ok(self
			.chapters
			.iter()
			.enumerate()
			.map(|(idx, (path, title, _))| PublicationSpineItem {
				spine_index: idx,
				idref: format!("part-{idx}"),
				id: Some(format!("part-{idx}")),
				package_path: Some((*path).to_string()),
				media_type: "application/xhtml+xml".to_string(),
				title: Some((*title).to_string()),
				linear: true,
				properties: None,
			})
			.collect())
	}

	fn resources(&mut self) -> Result<Vec<PublicationResource>, ReadiumError> {
		Ok(self
			.chapters
			.iter()
			.enumerate()
			.map(|(idx, (path, _, _))| PublicationResource {
				id: format!("part-{idx}"),
				package_path: (*path).to_string(),
				media_type: "application/xhtml+xml".to_string(),
				properties: None,
				is_spine_item: true,
			})
			.collect())
	}

	fn toc(&mut self) -> Result<Vec<PublicationTocEntry>, ReadiumError> {
		Ok(self
			.chapters
			.iter()
			.enumerate()
			.map(|(idx, (path, title, _))| PublicationTocEntry {
				label: (*title).to_string(),
				href: (*path).to_string(),
				media_type: Some("application/xhtml+xml".to_string()),
				play_order: idx as u32,
				children: vec![],
			})
			.collect())
	}

	fn root_info(&mut self) -> Result<PublicationRootInfo, ReadiumError> {
		Ok(PublicationRootInfo {
			root_base: String::new(),
			root_file: String::new(),
			extra_css: vec![],
			raw_metadata: HashMap::from([(
				"title".to_string(),
				vec![self.title.clone()],
			)]),
		})
	}

	fn read_resource(
		&mut self,
		normalized_path: &str,
	) -> Result<PublicationResourceData, ReadiumError> {
		self.chapters
			.iter()
			.find(|(path, _, _)| *path == normalized_path)
			.map(|(_, title, text)| PublicationResourceData {
				media_type: "application/xhtml+xml".to_string(),
				bytes: format!(
					"<html><head><title>{title}</title></head><body><p>{text}</p></body></html>"
				)
				.into_bytes(),
			})
			.ok_or_else(|| ReadiumError::ResourceNotFound(normalized_path.to_string()))
	}

	fn position_weight(&mut self, spine_index: usize) -> Option<usize> {
		self.chapters
			.get(spine_index)
			.map(|(_, _, text)| text.len().max(1))
	}

	fn search_weight(&mut self, spine_index: usize) -> Option<usize> {
		self.chapters
			.get(spine_index)
			.map(|(_, _, text)| text.len().max(1))
	}

	fn read_spine_searchable_text(
		&mut self,
		spine_index: usize,
		remaining_byte_budget: usize,
		_max_item_bytes: usize,
		cancel: &CancellationToken,
	) -> Result<SpineSearchText, EpubSearchError> {
		if cancel.is_cancelled() {
			return Err(EpubSearchError::Cancelled);
		}
		let Some((_, _, text)) = self.chapters.get(spine_index) else {
			return Ok(SpineSearchText::Skip);
		};
		if text.len() > remaining_byte_budget {
			return Ok(SpineSearchText::BudgetExceeded);
		}
		Ok(SpineSearchText::Text {
			plain: (*text).to_string(),
			bytes_scanned: text.len(),
		})
	}
}

#[test]
fn test_mock_publication_drives_readium_search_and_outline() {
	let mut mock = MockPublication {
		title: "Format Agnostic Book".to_string(),
		chapters: vec![
			("part-0.xhtml", "Part 1", "Alpha starlight beacon"),
			("part-1.xhtml", "Part 2", "Second starlight chapter"),
		],
	};

	let manifest = ReadiumManifestGenerator::generate_manifest_from(
		"https://example.com/api/v2/epub/1",
		&mut mock,
	)
	.expect("manifest from mock");
	assert_eq!(manifest.metadata.title, "Format Agnostic Book");
	assert_eq!(manifest.reading_order.len(), 2);
	assert_eq!(manifest.toc.len(), 2);

	let positions = ReadiumManifestGenerator::generate_positions_from(
		"https://example.com/api/v2/epub/1",
		&mut mock,
	)
	.expect("positions from mock");
	assert_eq!(positions.total, 2);

	let outline = PublicationOutline::from_open(&mut mock).expect("outline from mock");
	assert_eq!(outline.spine.len(), 2);
	assert_eq!(outline.toc.len(), 2);

	let cancel = CancellationToken::new();
	let first_page = search_open_publication(
		&mut mock,
		"https://example.com/api/v2/epub/1",
		EpubSearchOptions::new("starlight").with_limit(1),
		&cancel,
	)
	.expect("first search page");
	assert_eq!(first_page.results.len(), 1);
	assert_eq!(first_page.results[0].spine_index, 0);
	let cursor = EpubSearchOptions::decode_cursor(
		first_page.next_cursor.as_deref().expect("cursor"),
	)
	.expect("decode cursor");

	let second_page = search_open_publication(
		&mut mock,
		"https://example.com/api/v2/epub/1",
		EpubSearchOptions::new("starlight")
			.with_limit(1)
			.with_cursor(Some(cursor)),
		&cancel,
	)
	.expect("second search page");
	assert_eq!(second_page.results.len(), 1);
	assert_eq!(second_page.results[0].spine_index, 1);

	let missing = mock.read_resource("missing.xhtml");
	assert!(matches!(missing, Err(ReadiumError::ResourceNotFound(_))));
}
