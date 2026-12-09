use std::{collections::HashMap, io::Cursor, path::Path};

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
			PublicationTocEntry, RarFormat, SpineSearchText, ZipFormat, by_extension,
			capabilities_for_extension, detect_path, is_supported_path, kobo_extensions,
			readium_extensions, supported_formats, validate_book_upload,
			validate_series_upload_entry,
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
	assert!(!epub.matches_file_name("book.pdf"));

	assert!(pdf.matches_file_name("manual.pdf"));
	assert!(pdf.matches_file_name("MANUAL.PDF"));
	assert!(!pdf.matches_file_name(".pdf"));

	assert!(rar.matches_file_name("issue.cbr"));
	assert!(rar.matches_file_name("ISSUE.CBR"));
	assert!(rar.matches_file_name("archive.rar"));
	assert!(!rar.matches_file_name(".cbr"));

	assert!(zip.matches_file_name("issue.cbz"));
	assert!(zip.matches_file_name("ISSUE.CBZ"));
	assert!(zip.matches_file_name("archive.zip"));
	assert!(!zip.matches_file_name(".cbz"));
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
	let mut epub_reader = Cursor::new(epub_bytes);
	assert!(validate_book_upload("novel.epub", &mut epub_reader).is_ok());

	// Spoofed PNG uploaded as .cbz must fail magic-byte validation.
	let png_magic = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR";
	let mut fake_cbz = Cursor::new(png_magic);
	assert!(validate_book_upload("spoofed.cbz", &mut fake_cbz).is_err());

	// Disallowed extension must fail.
	let mut exe = Cursor::new(b"MZ\x90\x00");
	assert!(validate_book_upload("bad.exe", &mut exe).is_err());

	// Series zip sidecars allow valid PNG & JSON while rejecting invalid JSON.
	assert!(validate_series_upload_entry("cover.png", &mut &png_magic[..]).is_ok());
	assert!(
		validate_series_upload_entry("meta.json", &mut &b"{\"ok\":true}"[..]).is_ok()
	);
	assert!(validate_series_upload_entry("bad.json", &mut &b"not json"[..]).is_err());

	// JSON with a leading UTF-8 BOM should be accepted.
	let bom_json = b"\xEF\xBB\xBF{\"title\":\"Series\"}";
	assert!(validate_series_upload_entry("series.json", &mut &bom_json[..]).is_ok());

	// JSON where a 2-byte Cyrillic character straddles the 128-byte sample boundary.
	let mut split_utf8_json = String::from("{\"title\":\"");
	split_utf8_json.push_str(&"a".repeat(127 - split_utf8_json.len()));
	split_utf8_json.push_str("Я\"}");
	assert_eq!(split_utf8_json.as_bytes()[127], 0xD0);
	assert!(
		validate_series_upload_entry("series.json", &mut split_utf8_json.as_bytes())
			.is_ok()
	);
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
			.map(|(idx, (path, title, text))| PublicationSpineItem {
				spine_index: idx,
				idref: format!("part-{idx}"),
				id: Some(format!("part-{idx}")),
				package_path: Some((*path).to_string()),
				media_type: "application/xhtml+xml".to_string(),
				title: Some((*title).to_string()),
				linear: true,
				properties: None,
				position_weight: Some(text.len().max(1)),
				search_weight: Some(text.len().max(1)),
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

	let generator =
		ReadiumManifestGenerator::new("unused", "https://example.com/api/v2/epub/1");
	let manifest = generator
		.generate_manifest_from(&mut mock)
		.expect("manifest from mock");
	assert_eq!(manifest.metadata.title, "Format Agnostic Book");
	assert_eq!(manifest.reading_order.len(), 2);
	assert_eq!(manifest.toc.len(), 2);

	let positions = generator
		.generate_positions_from(&mut mock)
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
