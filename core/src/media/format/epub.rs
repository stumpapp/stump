use std::{
	collections::HashMap,
	fs::File,
	io::{BufReader, Read},
	path::{Path, PathBuf},
};

use epub::doc::{EpubDoc, NavPoint};
use models::shared::{
	enums::OrganizationMode,
	format::{FormatCapabilities, ProgressModel, ReaderEngine, ThumbnailCapability},
};
use quick_xml::{Reader, events::Event};
use tokio_util::sync::CancellationToken;
use zip::ZipArchive;

use crate::{
	config::StumpConfig,
	fs_utils::ContentType,
	media::{
		format::{
			FormatDescriptor, MediaFormatHandler, OpenPublication, PublicationMetadata,
			PublicationResource, PublicationResourceData, PublicationRootInfo,
			PublicationSource, PublicationSpineItem, PublicationTocEntry,
			SpineSearchText,
		},
		processor::{
			MediaProcessorOptions, ProcessedMediaFile,
			epub::{
				EpubProcessor, get_cover, get_cover_content_type, normalize_resource_path,
			},
			error::MediaProcessorError,
		},
	},
	metadata::ProcessedMediaMetadata,
	readium::{
		EpubSearchError, ReadiumError,
		search::{
			EPUB_SEARCH_MAX_ITEM_BYTES, EPUB_SEARCH_READ_CHUNK_SIZE,
			extract_searchable_text, is_searchable_mime,
		},
	},
};

/// Format handler for EPUB ebooks.
pub struct EpubFormat;

const DESCRIPTOR: FormatDescriptor = FormatDescriptor {
	id: "epub",
	display_name: "EPUB",
	extensions: &["epub"],
	upload_extensions: &["epub"],
	content_type: ContentType::EPUB_ZIP,
	fallback_content_types: &[],
	accepted_upload_mimes: &["application/epub+zip", "application/zip"],
	capabilities: FormatCapabilities {
		default_reader: Some(ReaderEngine::Reflowable),
		supports_native_viewer: false,
		progress_model: ProgressModel::Locator,
		thumbnail: ThumbnailCapability::CoverOnly,
		supports_page_analysis: false,
		supports_readium: true,
		supports_search: true,
		supports_opds_pse: false,
		supports_kobo_sync: true,
	},
};

impl MediaFormatHandler for EpubFormat {
	fn descriptor(&self) -> &'static FormatDescriptor {
		&DESCRIPTOR
	}

	fn generate_stump_hash(&self, path: &Path) -> Result<String, MediaProcessorError> {
		EpubProcessor.generate_stump_hash(path)
	}

	fn process_metadata(
		&self,
		path: &Path,
		organization_mode: OrganizationMode,
		_config: &StumpConfig,
	) -> Result<Option<ProcessedMediaMetadata>, MediaProcessorError> {
		EpubProcessor.process_metadata(path, organization_mode)
	}

	fn process(
		&self,
		path: &Path,
		options: &MediaProcessorOptions,
		_config: &StumpConfig,
	) -> Result<ProcessedMediaFile, MediaProcessorError> {
		EpubProcessor.process(path, options.clone())
	}

	fn extract_cover(
		&self,
		path: &Path,
		_config: &StumpConfig,
	) -> Result<Option<(ContentType, Vec<u8>)>, MediaProcessorError> {
		match get_cover(path) {
			Ok(cover) => Ok(Some(cover)),
			Err(MediaProcessorError::CoverNotFound) => Ok(None),
			Err(err) => Err(err),
		}
	}

	fn cover_content_type(
		&self,
		path: &Path,
		_config: &StumpConfig,
	) -> Result<Option<ContentType>, MediaProcessorError> {
		get_cover_content_type(path)
	}

	fn as_publication(&self) -> Option<&dyn PublicationSource> {
		Some(self)
	}
}

impl PublicationSource for EpubFormat {
	fn open(&self, path: &Path) -> Result<Box<dyn OpenPublication>, ReadiumError> {
		let doc =
			EpubDoc::new(path).map_err(|e| ReadiumError::EpubOpen(e.to_string()))?;
		Ok(Box::new(EpubPublication {
			path: path.to_path_buf(),
			doc,
			zip_index: None,
		}))
	}
}

/// EPUB 3 defines page progression as "ltr", "rtl" or "default"; only the
/// first two specify a direction, so anything else normalizes to `None` and
/// callers fall back to their own defaults.
fn normalize_progression(value: &str) -> Option<String> {
	let value = value.trim().to_lowercase();
	matches!(value.as_str(), "ltr" | "rtl").then_some(value)
}

fn path_to_utf8_string(path: &Path) -> Result<String, ReadiumError> {
	path.to_str()
		.map(ToString::to_string)
		.ok_or_else(|| ReadiumError::EpubRead("Invalid path".to_string()))
}

fn nav_point_to_toc_entry(nav: &NavPoint) -> Result<PublicationTocEntry, ReadiumError> {
	let href = path_to_utf8_string(&nav.content)?;
	let children = nav
		.children
		.iter()
		.map(nav_point_to_toc_entry)
		.collect::<Result<Vec<_>, _>>()?;

	Ok(PublicationTocEntry {
		label: nav.label.clone(),
		href,
		media_type: Some("application/xhtml+xml".to_string()),
		play_order: nav.play_order.unwrap_or(0) as u32,
		children,
	})
}

fn package_path_for_zip(path: &str) -> String {
	path.trim_start_matches('/')
		.split('#')
		.next()
		.unwrap_or(path)
		.to_string()
}

struct ZipEntryIndices {
	raw: HashMap<String, usize>,
	decoded: HashMap<String, usize>,
}

fn build_zip_entry_indices<R: Read + std::io::Seek>(
	archive: &ZipArchive<R>,
) -> ZipEntryIndices {
	let mut raw = HashMap::with_capacity(archive.len());
	let mut decoded = HashMap::with_capacity(archive.len());

	for index in 0..archive.len() {
		let Some(name) = archive.name_for_index(index) else {
			continue;
		};
		raw.entry(name.to_string()).or_insert(index);
		if let Ok(decoded_name) = urlencoding::decode(name) {
			decoded.entry(decoded_name.into_owned()).or_insert(index);
		}
	}

	ZipEntryIndices { raw, decoded }
}

fn find_zip_index(indices: &ZipEntryIndices, path: &str) -> Option<usize> {
	indices.raw.get(path).copied().or_else(|| {
		urlencoding::decode(path)
			.ok()
			.and_then(|decoded_path| indices.decoded.get(decoded_path.as_ref()).copied())
	})
}

fn read_zip_entry_bounded<R: Read + std::io::Seek>(
	archive: &mut ZipArchive<R>,
	index: usize,
	max_bytes: usize,
	cancel: &CancellationToken,
) -> Result<Vec<u8>, EpubSearchError> {
	let mut file = archive.by_index(index).map_err(ReadiumError::from)?;
	let mut buf = Vec::with_capacity(max_bytes.min(EPUB_SEARCH_MAX_ITEM_BYTES));
	let mut chunk = [0u8; EPUB_SEARCH_READ_CHUNK_SIZE];
	loop {
		if cancel.is_cancelled() {
			return Err(EpubSearchError::Cancelled);
		}
		let n = file.read(&mut chunk).map_err(ReadiumError::from)?;
		if n == 0 {
			break;
		}
		if buf.len() + n > max_bytes {
			return Err(ReadiumError::EpubRead(
				"spine item exceeded byte bound while reading".to_string(),
			)
			.into());
		}
		buf.extend_from_slice(&chunk[..n]);
	}
	Ok(buf)
}

/// Active EPUB session backing Readium manifests, streaming resources, outlines, and search.
pub struct EpubPublication {
	path: PathBuf,
	doc: EpubDoc<BufReader<File>>,
	zip_index: Option<(ZipArchive<BufReader<File>>, ZipEntryIndices)>,
}

impl EpubPublication {
	fn ensure_zip_archive(
		&mut self,
	) -> Result<&mut (ZipArchive<BufReader<File>>, ZipEntryIndices), ReadiumError> {
		if self.zip_index.is_none() {
			let zip_file = File::open(&self.path)?;
			let archive = ZipArchive::new(BufReader::new(zip_file))?;
			let indices = build_zip_entry_indices(&archive);
			self.zip_index = Some((archive, indices));
		}
		self.zip_index
			.as_mut()
			.ok_or_else(|| ReadiumError::EpubRead("Missing EPUB zip archive".to_string()))
	}

	/// Read `page-progression-direction` from the OPF `<spine>` element.
	fn spine_reading_progression(&mut self) -> Option<String> {
		let root_file = self.doc.root_file.clone();
		let opf = self.doc.get_resource_str_by_path(root_file)?;
		let mut reader = Reader::from_str(&opf);
		reader.config_mut().trim_text(true);
		let mut buf = Vec::new();
		loop {
			match reader.read_event_into(&mut buf) {
				Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
					if e.local_name().as_ref() == b"spine" {
						return e
							.attributes()
							.flatten()
							.find(|attr| {
								attr.key.as_ref() == b"page-progression-direction"
							})
							.and_then(|attr| attr.unescape_value().ok())
							.and_then(|value| normalize_progression(&value));
					}
				},
				Ok(Event::Eof) | Err(_) => return None,
				_ => {},
			}
			buf.clear();
		}
	}

	fn build_toc_title_index(
		&self,
	) -> (HashMap<String, String>, HashMap<String, Option<String>>) {
		let root_base = self
			.doc
			.root_base
			.to_string_lossy()
			.trim_matches('/')
			.to_string();
		let mut by_path = HashMap::with_capacity(self.doc.toc.len());
		let mut by_file_name: HashMap<String, Option<String>> = HashMap::new();
		for nav in &self.doc.toc {
			let raw = nav.content.to_string_lossy();
			let without_fragment = raw.split('#').next().unwrap_or(raw.as_ref());
			let normalized = without_fragment.trim_start_matches('/');
			if !normalized.is_empty() {
				let is_new_path = !by_path.contains_key(normalized);
				by_path
					.entry(normalized.to_string())
					.or_insert_with(|| nav.label.clone());
				if !root_base.is_empty()
					&& !normalized.starts_with(&format!("{root_base}/"))
				{
					let resolved = format!("{root_base}/{normalized}");
					by_path.entry(resolved).or_insert_with(|| nav.label.clone());
				}
				if is_new_path {
					if let Some(file_name) =
						Path::new(normalized).file_name().and_then(|n| n.to_str())
					{
						by_file_name
							.entry(file_name.to_string())
							.and_modify(|existing| *existing = None)
							.or_insert_with(|| Some(nav.label.clone()));
					}
				}
			}
		}
		(by_path, by_file_name)
	}

	fn entry_uncompressed_size(
		&mut self,
		package_path: &str,
	) -> Result<Option<usize>, ReadiumError> {
		let (archive, indices) = self.ensure_zip_archive()?;
		let zip_path = package_path_for_zip(package_path);
		let Some(idx) = find_zip_index(indices, &zip_path) else {
			return Ok(None);
		};
		match archive.by_index(idx) {
			Ok(file) => Ok(Some(file.size() as usize)),
			Err(_) => Ok(None),
		}
	}
}

impl OpenPublication for EpubPublication {
	fn fallback_title(&self) -> String {
		self.path
			.file_stem()
			.map(|s| s.to_string_lossy().to_string())
			.filter(|s| !s.is_empty())
			.unwrap_or_else(|| "Untitled".to_string())
	}

	fn metadata(&mut self) -> Result<PublicationMetadata, ReadiumError> {
		let reading_progression = self
			.spine_reading_progression()
			.or_else(|| {
				self.doc
					.metadata
					.iter()
					.find(|m| m.property == "direction")
					.and_then(|m| normalize_progression(&m.value))
			})
			.unwrap_or_else(|| "ltr".to_string());

		let get_first = |key: &str| -> Option<String> {
			self.doc
				.metadata
				.iter()
				.find(|m| m.property == key)
				.map(|m| m.value.clone())
		};
		let get_all = |key: &str| -> Vec<String> {
			self.doc
				.metadata
				.iter()
				.filter(|m| m.property == key)
				.map(|m| m.value.clone())
				.collect()
		};

		Ok(PublicationMetadata {
			title: get_first("title"),
			identifier: get_first("identifier"),
			authors: get_all("creator"),
			publisher: get_first("publisher"),
			language: get_first("language"),
			published: get_first("date"),
			modified: None,
			description: get_first("description"),
			number_of_pages: Some(self.doc.get_num_chapters() as u32),
			reading_progression,
		})
	}

	fn raw_spine_len(&self) -> usize {
		self.doc.spine.len()
	}

	fn spine(&mut self) -> Result<Vec<PublicationSpineItem>, ReadiumError> {
		let (toc_by_path, toc_by_file_name) = self.build_toc_title_index();
		let mut spine_basename_counts: HashMap<String, usize> =
			HashMap::with_capacity(self.doc.spine.len());
		for item in &self.doc.spine {
			if let Some(res) = self.doc.resources.get(&item.idref) {
				if let Some(file_name) = res.path.file_name().and_then(|n| n.to_str()) {
					*spine_basename_counts
						.entry(file_name.to_string())
						.or_insert(0) += 1;
				}
			}
		}

		let mut items = Vec::with_capacity(self.doc.spine.len());

		for (spine_index, item) in self.doc.spine.iter().enumerate() {
			let (package_path, media_type, title) =
				match self.doc.resources.get(&item.idref) {
					Some(res) => {
						let pkg_path = path_to_utf8_string(&res.path)?;
						let normalized_pkg = pkg_path.trim_start_matches('/');
						let title = toc_by_path
							.get(normalized_pkg)
							.or_else(|| toc_by_path.get(&item.idref))
							.or_else(|| {
								let file_name = Path::new(normalized_pkg)
									.file_name()
									.and_then(|n| n.to_str())?;
								if spine_basename_counts.get(file_name) == Some(&1) {
									toc_by_file_name.get(file_name)?.as_ref()
								} else {
									None
								}
							})
							.cloned();
						(Some(pkg_path), res.mime.clone(), title)
					},
					None => (None, "application/xhtml+xml".to_string(), None),
				};

			items.push(PublicationSpineItem {
				spine_index,
				idref: item.idref.clone(),
				id: item.id.clone(),
				package_path,
				media_type,
				title,
				linear: item.linear,
				properties: item.properties.clone(),
			});
		}

		Ok(items)
	}

	fn resources(&mut self) -> Result<Vec<PublicationResource>, ReadiumError> {
		let spine_idrefs: std::collections::HashSet<&str> = self
			.doc
			.spine
			.iter()
			.map(|item| item.idref.as_str())
			.collect();

		let mut out = Vec::with_capacity(self.doc.resources.len());
		for (id, res) in &self.doc.resources {
			out.push(PublicationResource {
				id: id.clone(),
				package_path: path_to_utf8_string(&res.path)?,
				media_type: res.mime.clone(),
				properties: res.properties.clone(),
				is_spine_item: spine_idrefs.contains(id.as_str()),
			});
		}
		Ok(out)
	}

	fn toc(&mut self) -> Result<Vec<PublicationTocEntry>, ReadiumError> {
		self.doc.toc.iter().map(nav_point_to_toc_entry).collect()
	}

	fn root_info(&mut self) -> Result<PublicationRootInfo, ReadiumError> {
		let root_base = path_to_utf8_string(&self.doc.root_base)?;
		let root_file = path_to_utf8_string(&self.doc.root_file)?;
		let raw_metadata = self.doc.metadata.iter().fold(
			HashMap::new(),
			|mut map: HashMap<String, Vec<String>>, item| {
				map.entry(item.property.clone())
					.or_default()
					.push(item.value.clone());
				map
			},
		);

		Ok(PublicationRootInfo {
			root_base,
			root_file,
			extra_css: self.doc.extra_css.clone(),
			raw_metadata,
		})
	}

	fn read_resource(
		&mut self,
		normalized_path: &str,
	) -> Result<PublicationResourceData, ReadiumError> {
		let adjusted_path = normalize_resource_path(PathBuf::from(normalized_path), "");
		let bytes = self
			.doc
			.get_resource_by_path(adjusted_path.as_path())
			.ok_or_else(|| {
				tracing::debug!(?adjusted_path, "EPUB resource not found");
				ReadiumError::ResourceNotFound(normalized_path.to_string())
			})?;

		let media_type = self
			.doc
			.get_resource_mime_by_path(adjusted_path.as_path())
			.unwrap_or_else(|| {
				tracing::warn!(
					?adjusted_path,
					"Failed to resolve explicit resource mime; falling back to extension",
				);
				ContentType::from_path(adjusted_path.as_path()).mime_type()
			});

		Ok(PublicationResourceData { media_type, bytes })
	}

	fn position_weight(&mut self, spine_index: usize) -> Option<usize> {
		let idref = self.doc.spine.get(spine_index)?.idref.clone();
		self.doc
			.get_resource_compressed_size(&idref)
			.map(|s| s as usize)
	}

	fn search_weight(&mut self, spine_index: usize) -> Option<usize> {
		let idref = self.doc.spine.get(spine_index)?.idref.clone();
		let package_path = self.doc.resources.get(&idref)?.path.clone();
		let pkg_str = package_path.to_str()?;
		self.entry_uncompressed_size(pkg_str).ok().flatten()
	}

	fn read_spine_searchable_text(
		&mut self,
		spine_index: usize,
		remaining_byte_budget: usize,
		max_item_bytes: usize,
		cancel: &CancellationToken,
	) -> Result<SpineSearchText, EpubSearchError> {
		let Some(spine_item) = self.doc.spine.get(spine_index).cloned() else {
			return Ok(SpineSearchText::Skip);
		};
		let Some(resource) = self.doc.resources.get(&spine_item.idref).cloned() else {
			return Ok(SpineSearchText::Skip);
		};
		if !is_searchable_mime(&resource.mime) {
			return Ok(SpineSearchText::Skip);
		}

		let package_path = resource.path.to_string_lossy().to_string();
		let zip_path = package_path_for_zip(&package_path);
		let (archive, indices) = self.ensure_zip_archive()?;
		let Some(entry_index) = find_zip_index(indices, &zip_path) else {
			tracing::warn!(path = %zip_path, "spine resource missing from zip; skipping");
			return Ok(SpineSearchText::Skip);
		};

		let uncompressed = match archive.by_index(entry_index) {
			Ok(file) => file.size() as usize,
			Err(error) => {
				tracing::warn!(path = %zip_path, %error, "failed to inspect spine resource; skipping");
				return Ok(SpineSearchText::TruncatedSkip);
			},
		};

		if uncompressed == 0 || uncompressed > max_item_bytes {
			tracing::warn!(
				path = %zip_path,
				uncompressed,
				max = max_item_bytes,
				"skipping oversized or empty spine item"
			);
			return Ok(SpineSearchText::TruncatedSkip);
		}

		if uncompressed > remaining_byte_budget {
			return Ok(SpineSearchText::BudgetExceeded);
		}

		let max_bytes = uncompressed.min(max_item_bytes).min(remaining_byte_budget);
		let bytes = match read_zip_entry_bounded(archive, entry_index, max_bytes, cancel)
		{
			Ok(bytes) => bytes,
			Err(EpubSearchError::Cancelled) => {
				return Err(EpubSearchError::Cancelled);
			},
			Err(error) => {
				tracing::warn!(path = %zip_path, %error, "failed to read spine resource; skipping");
				return Ok(SpineSearchText::TruncatedSkip);
			},
		};

		let bytes_scanned = bytes.len();
		let plain = extract_searchable_text(&bytes);
		if plain.is_empty() {
			return Ok(SpineSearchText::Skip);
		}

		Ok(SpineSearchText::Text {
			plain,
			bytes_scanned,
		})
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::io::Write;
	use tempfile::TempDir;

	#[derive(Default)]
	struct TestEpubOptions<'a> {
		progression: Option<&'a str>,
		prefixed_spine: bool,
		legacy_direction_meta: Option<&'a str>,
		extra_resources: Vec<(&'a str, &'a [u8])>,
	}

	fn write_test_epub(path: &Path, options: TestEpubOptions<'_>) {
		let file = File::create(path).expect("create epub");
		let mut zip = zip::ZipWriter::new(file);
		let zip_options = zip::write::FileOptions::<()>::default();

		zip.start_file("mimetype", zip_options).expect("mimetype");
		zip.write_all(b"application/epub+zip")
			.expect("mimetype bytes");
		zip.start_file("META-INF/container.xml", zip_options)
			.expect("container");
		zip.write_all(
			br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
	<rootfiles>
		<rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
	</rootfiles>
</container>"#,
		)
		.expect("container bytes");

		let spine = match options.progression {
			Some(dir) if options.prefixed_spine => format!(
				r#"<opf:spine xmlns:opf="http://www.idpf.org/2007/opf" page-progression-direction="{dir}"><itemref idref="ch1"/></opf:spine>"#
			),
			Some(dir) => format!(
				r#"<spine page-progression-direction="{dir}"><itemref idref="ch1"/></spine>"#
			),
			None => r#"<spine><itemref idref="ch1"/></spine>"#.to_string(),
		};
		let legacy_direction_meta = options
			.legacy_direction_meta
			.map(|dir| format!(r#"<meta name="direction" content="{dir}"/>"#))
			.unwrap_or_default();
		let opf = format!(
			r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid">
	<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
		<dc:identifier id="uid">urn:uuid:stump-spine-test</dc:identifier>
		<dc:title>Spine Test</dc:title>
		<dc:language>zh-TW</dc:language>
		{legacy_direction_meta}
	</metadata>
	<manifest>
		<item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
	</manifest>
	{spine}
</package>"#
		);
		zip.start_file("OEBPS/content.opf", zip_options)
			.expect("opf");
		zip.write_all(opf.as_bytes()).expect("opf bytes");

		zip.start_file("OEBPS/ch1.xhtml", zip_options)
			.expect("chapter");
		zip.write_all(
			br#"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml"><head><title>Chapter 1</title></head><body><p>Hello</p></body></html>"#,
		)
		.expect("chapter bytes");

		for (name, contents) in &options.extra_resources {
			zip.start_file(format!("OEBPS/{name}"), zip_options)
				.expect("extra resource");
			zip.write_all(contents).expect("extra resource bytes");
		}

		zip.finish().expect("finish zip");
	}

	fn open_test_epub(options: TestEpubOptions<'_>) -> (TempDir, EpubPublication) {
		let temp = tempfile::tempdir().expect("tempdir");
		let path = temp.path().join("book.epub");
		write_test_epub(&path, options);
		let doc = EpubDoc::new(&path).expect("open epub");
		let pub_handle = EpubPublication {
			path,
			doc,
			zip_index: None,
		};
		(temp, pub_handle)
	}

	#[test]
	fn test_spine_reading_progression_returns_none_when_no_spine_element() {
		let (_temp, mut epub) = open_test_epub(TestEpubOptions {
			progression: Some("rtl"),
			..TestEpubOptions::default()
		});
		epub.doc.root_file = PathBuf::from("OEBPS/ch1.xhtml");
		assert_eq!(epub.spine_reading_progression(), None);
	}

	#[test]
	fn test_spine_reading_progression_returns_none_on_malformed_xml() {
		let (_temp, mut epub) = open_test_epub(TestEpubOptions {
			progression: Some("rtl"),
			extra_resources: vec![("malformed.xhtml", b"<root><a></root>" as &[u8])],
			..TestEpubOptions::default()
		});
		epub.doc.root_file = PathBuf::from("OEBPS/malformed.xhtml");
		assert_eq!(epub.spine_reading_progression(), None);
	}

	#[test]
	fn read_zip_entry_bounded_enforces_max_bytes() {
		use std::io::Cursor;

		let payload = vec![b'a'; 256];
		let mut raw = Cursor::new(Vec::new());
		{
			let mut zip = zip::ZipWriter::new(&mut raw);
			let options = zip::write::FileOptions::<()>::default();
			zip.start_file("chapter.xhtml", options)
				.expect("start zip entry");
			zip.write_all(&payload).expect("write zip entry");
			zip.finish().expect("finish zip");
		}
		raw.set_position(0);

		let mut archive = ZipArchive::new(raw).expect("open zip archive");
		let cancel = CancellationToken::new();

		let err = read_zip_entry_bounded(&mut archive, 0, 64, &cancel).unwrap_err();
		assert!(matches!(
			err,
			EpubSearchError::File(ReadiumError::EpubRead(_))
		));

		let bytes =
			read_zip_entry_bounded(&mut archive, 0, 256, &cancel).expect("within bound");
		assert_eq!(bytes, payload);
	}

	#[cfg(unix)]
	#[test]
	fn path_to_utf8_string_rejects_non_utf8_path() {
		use std::{ffi::OsString, os::unix::ffi::OsStringExt};

		let invalid_os = OsString::from_vec(vec![255]);
		let err = path_to_utf8_string(Path::new(&invalid_os)).unwrap_err();
		assert!(matches!(err, ReadiumError::EpubRead(_)));
	}

	#[test]
	fn spine_does_not_collide_toc_titles_on_shared_basename() {
		let temp = tempfile::tempdir().expect("tempdir");
		let path = temp.path().join("shared_basename.epub");
		{
			let file = File::create(&path).expect("create epub");
			let mut zip = zip::ZipWriter::new(file);
			let zip_options = zip::write::FileOptions::<()>::default();

			zip.start_file("mimetype", zip_options).expect("mimetype");
			zip.write_all(b"application/epub+zip")
				.expect("mimetype bytes");
			zip.start_file("META-INF/container.xml", zip_options)
				.expect("container");
			zip.write_all(
				br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
	<rootfiles>
		<rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
	</rootfiles>
</container>"#,
			)
			.expect("container bytes");

			zip.start_file("OEBPS/content.opf", zip_options)
				.expect("opf");
			zip.write_all(
				br#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="uid">
	<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
		<dc:identifier id="uid">urn:uuid:stump-toc-collision</dc:identifier>
		<dc:title>Collision Test</dc:title>
		<dc:language>en</dc:language>
	</metadata>
	<manifest>
		<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
		<item id="p1" href="part1/index.xhtml" media-type="application/xhtml+xml"/>
		<item id="p2" href="part2/index.xhtml" media-type="application/xhtml+xml"/>
	</manifest>
	<spine toc="ncx">
		<itemref idref="p1"/>
		<itemref idref="p2"/>
	</spine>
</package>"#,
			)
			.expect("opf bytes");

			zip.start_file("OEBPS/toc.ncx", zip_options).expect("ncx");
			zip.write_all(
				br#"<?xml version="1.0" encoding="UTF-8"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1">
	<navMap>
		<navPoint id="navPoint-1" playOrder="1">
			<navLabel><text>Part One</text></navLabel>
			<content src="part1/index.xhtml"/>
		</navPoint>
	</navMap>
</ncx>"#,
			)
			.expect("ncx bytes");

			for entry in ["OEBPS/part1/index.xhtml", "OEBPS/part2/index.xhtml"] {
				zip.start_file(entry, zip_options).expect("chapter");
				zip.write_all(
					br#"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml"><body><p>Body</p></body></html>"#,
				)
				.expect("chapter bytes");
			}

			zip.finish().expect("finish zip");
		}

		let doc = EpubDoc::new(&path).expect("open epub");
		let mut publication = EpubPublication {
			path,
			doc,
			zip_index: None,
		};
		let spine = publication.spine().expect("spine");
		assert_eq!(spine.len(), 2);
		assert_eq!(spine[0].title.as_deref(), Some("Part One"));
		assert_eq!(spine[1].title, None);
	}
}
