use std::path::Path;

use models::shared::readium::{
	RWPMLink, RWPMLinkBuilder, RWPMMetadata, RWPMMetadataBuilder, RWPMPosition,
	RWPMPositionBuilder, RWPMPositionLocationsBuilder, RWPMPositions,
	RWPMPositionsBuilder, RWPManifest, RWPManifestBuilder,
};

use super::error::ReadiumError;
use crate::media::format::{
	OpenPublication, PublicationSpineItem, PublicationTocEntry, open_publication,
};

/// A format-agnostic generator for Readium Web Publication Manifests and position lists.
pub struct ReadiumManifestGenerator {
	path: String,
	base_url: String,
}

struct SpineItemMetadata {
	package_path: String,
	media_type: String,
	title: Option<String>,
	position_count: usize,
}

/// The size of each "page" for positions generation.
/// See the following:
/// - https://wiki.mobileread.com/wiki/Adobe_Digital_Editions#Page_numbers
/// - https://github.com/readium/architecture/issues/123
const PAGE_LENGTH: usize = 1024;
const MAX_POSITIONS: usize = 20_000;

impl ReadiumManifestGenerator {
	pub fn new(path: impl Into<String>, base_url: impl Into<String>) -> Self {
		Self {
			path: path.into(),
			base_url: base_url.into(),
		}
	}

	/// Generate the Readium Web Publication Manifest by opening the file via the format registry.
	pub fn generate_manifest(&self) -> Result<RWPManifest, ReadiumError> {
		let mut publication = open_publication(Path::new(&self.path))?;
		Self::generate_manifest_from(&self.base_url, publication.as_mut())
	}

	/// Generate a Readium Web Publication Manifest from an already-opened [`OpenPublication`].
	pub fn generate_manifest_from(
		base_url: &str,
		publication: &mut dyn OpenPublication,
	) -> Result<RWPManifest, ReadiumError> {
		let metadata = Self::build_metadata(publication)?;
		let links = Self::generate_links(base_url)?;
		let spine = publication.spine()?;
		let reading_order = Self::generate_reading_order(base_url, &spine)?;
		let resources = Self::generate_resources(base_url, publication)?;
		let toc = Self::generate_toc(base_url, publication)?;

		RWPManifestBuilder::default()
			.metadata(metadata)
			.links(links)
			.reading_order(reading_order)
			.resources(resources)
			.toc(toc)
			.build()
			.map_err(|error| ReadiumError::Builder(error.to_string()))
	}

	/// Generate the Readium positions list by opening the file via the format registry.
	pub fn generate_positions(&self) -> Result<RWPMPositions, ReadiumError> {
		let mut publication = open_publication(Path::new(&self.path))?;
		Self::generate_positions_from(&self.base_url, publication.as_mut())
	}

	/// Generate a Readium positions list from an already-opened [`OpenPublication`].
	pub fn generate_positions_from(
		base_url: &str,
		publication: &mut dyn OpenPublication,
	) -> Result<RWPMPositions, ReadiumError> {
		let spine = publication.spine()?;
		let linear_items: Vec<(PublicationSpineItem, Option<usize>)> = spine
			.into_iter()
			.filter(|item| item.linear && item.package_path.is_some())
			.map(|item| {
				let weight = publication.position_weight(item.spine_index);
				(item, weight)
			})
			.collect();

		let total_weight: usize = linear_items
			.iter()
			.map(|(_, weight)| weight.unwrap_or(PAGE_LENGTH))
			.sum();
		let effective_page_length = PAGE_LENGTH.max(total_weight.div_ceil(MAX_POSITIONS));

		let spine_items: Vec<SpineItemMetadata> = linear_items
			.into_iter()
			.filter_map(|(item, position_weight)| {
				let package_path = item.package_path?;
				let weight = position_weight.unwrap_or(effective_page_length);
				let position_count = weight.div_ceil(effective_page_length).max(1);
				Some(SpineItemMetadata {
					package_path,
					media_type: item.media_type,
					title: item.title,
					position_count,
				})
			})
			.collect();

		let total_positions: usize = spine_items.iter().map(|r| r.position_count).sum();
		if total_positions == 0 {
			return Ok(RWPMPositions::default());
		}

		let mut positions: Vec<RWPMPosition> = Vec::with_capacity(total_positions);
		let mut book_position: usize = 1; // 1-based, book-wide

		for meta in spine_items {
			let href = rwpm_resource_url(base_url, &meta.package_path);
			for i in 0..meta.position_count {
				let progression = i as f64 / meta.position_count as f64;
				let total_progression =
					(book_position - 1) as f64 / total_positions as f64;

				let locations = RWPMPositionLocationsBuilder::default()
					.position(book_position as u32)
					.progression(progression)
					.total_progression(total_progression)
					.build()
					.map_err(|e| ReadiumError::Builder(e.to_string()))?;

				let mut builder = RWPMPositionBuilder::default();
				builder
					.href(href.clone())
					.media_type(meta.media_type.clone())
					.locations(locations);
				if i == 0 {
					if let Some(ref title) = meta.title {
						builder.title(title.clone());
					}
				}
				positions.push(
					builder
						.build()
						.map_err(|e| ReadiumError::Builder(e.to_string()))?,
				);

				book_position += 1;
			}
		}

		RWPMPositionsBuilder::default()
			.total(positions.len() as u32)
			.positions(positions)
			.build()
			.map_err(|e| ReadiumError::Builder(e.to_string()))
	}

	fn build_metadata(
		publication: &mut dyn OpenPublication,
	) -> Result<RWPMMetadata, ReadiumError> {
		let fallback_title = publication.fallback_title();
		let meta = publication.metadata()?;

		let title = meta.title.unwrap_or(fallback_title);
		let mut builder = RWPMMetadataBuilder::default();
		builder
			.title(title)
			.author(meta.authors)
			.reading_progression(meta.reading_progression);
		if let Some(number_of_pages) = meta.number_of_pages {
			builder.number_of_pages(number_of_pages);
		}
		if let Some(identifier) = meta.identifier {
			builder.identifier(identifier);
		}
		if let Some(publisher) = meta.publisher {
			builder.publisher(publisher);
		}
		if let Some(language) = meta.language {
			builder.language(language);
		}
		if let Some(published) = meta.published {
			builder.published(published);
		}
		if let Some(modified) = meta.modified {
			builder.modified(modified);
		}
		if let Some(description) = meta.description {
			builder.description(description);
		}
		builder
			.build()
			.map_err(|error| ReadiumError::Builder(error.to_string()))
	}

	fn generate_links(base_url: &str) -> Result<Vec<RWPMLink>, ReadiumError> {
		[
			RWPMLinkBuilder::default()
				.href(format!("{base_url}/manifest.json"))
				.media_type("application/webpub+json")
				.rel(vec!["self".to_string()])
				.build()
				.map_err(|error| ReadiumError::Builder(error.to_string())),
			// Required by @readium/shared Publication.positionsFromManifest() —
			// media type is how the client discovers the list (not rel alone).
			RWPMLinkBuilder::default()
				.href(format!("{base_url}/positions.json"))
				.media_type("application/vnd.readium.position-list+json")
				.build()
				.map_err(|error| ReadiumError::Builder(error.to_string())),
		]
		.into_iter()
		.collect()
	}

	fn generate_reading_order(
		base_url: &str,
		spine: &[PublicationSpineItem],
	) -> Result<Vec<RWPMLink>, ReadiumError> {
		let mut reading_order = Vec::with_capacity(spine.len());

		for item in spine {
			let Some(ref package_path) = item.package_path else {
				tracing::warn!(
					spine_idref = %item.idref,
					index = item.spine_index,
					"Spine item not found in resources"
				);
				continue;
			};

			let mut builder = RWPMLinkBuilder::default();
			builder
				.href(rwpm_resource_url(base_url, package_path))
				.media_type(item.media_type.clone());
			if let Some(ref title) = item.title {
				builder.title(title.clone());
			}

			reading_order.push(
				builder
					.build()
					.map_err(|error| ReadiumError::Builder(error.to_string()))?,
			);
		}

		Ok(reading_order)
	}

	fn generate_resources(
		base_url: &str,
		publication: &mut dyn OpenPublication,
	) -> Result<Vec<RWPMLink>, ReadiumError> {
		publication
			.resources()?
			.into_iter()
			.filter(|resource| !resource.is_spine_item)
			.map(|resource| {
				RWPMLinkBuilder::default()
					.href(rwpm_resource_url(base_url, &resource.package_path))
					.media_type(resource.media_type)
					.build()
					.map_err(|error| ReadiumError::Builder(error.to_string()))
			})
			.collect()
	}

	fn generate_toc(
		base_url: &str,
		publication: &mut dyn OpenPublication,
	) -> Result<Vec<RWPMLink>, ReadiumError> {
		publication
			.toc()?
			.iter()
			.map(|entry| Self::toc_entry_to_link(base_url, entry))
			.collect()
	}

	fn toc_entry_to_link(
		base_url: &str,
		entry: &PublicationTocEntry,
	) -> Result<RWPMLink, ReadiumError> {
		let children = entry
			.children
			.iter()
			.map(|child| Self::toc_entry_to_link(base_url, child))
			.collect::<Result<Vec<_>, _>>()?;
		RWPMLinkBuilder::default()
			.href(rwpm_resource_url(base_url, &entry.href))
			.media_type(
				entry
					.media_type
					.clone()
					.unwrap_or_else(|| "application/xhtml+xml".to_string()),
			)
			.title(&entry.label)
			.children(children)
			.build()
			.map_err(|error| ReadiumError::Builder(error.to_string()))
	}

	/// Build an absolute RWPM resource URL for a package-relative path.
	pub fn resource_url(&self, path: &str) -> String {
		rwpm_resource_url(&self.base_url, path)
	}

	/// Enumerate linear spine items with package paths, MIME types, and size weights
	/// used by both `positions.json` and whole-book search locators.
	pub fn enumerate_spine_for_positions(
		&self,
	) -> Result<Vec<SpinePositionMeta>, ReadiumError> {
		let mut publication = open_publication(Path::new(&self.path))?;
		enumerate_spine_for_publication(publication.as_mut())
	}
}

/// Absolute `/resource/{path}` href for a package-relative EPUB path.
pub fn rwpm_resource_url(base_url: &str, path: &str) -> String {
	let normalized = path.trim_start_matches('/');
	let (path_part, fragment) = match normalized.split_once('#') {
		Some((path, frag)) => (path, Some(frag)),
		None => (normalized, None),
	};

	let encoded = path_part
		.split('/')
		.map(|segment| urlencoding::encode(segment).into_owned())
		.collect::<Vec<_>>()
		.join("/");

	let mut url = format!("{}/resource/{}", base_url.trim_end_matches('/'), encoded);
	if let Some(frag) = fragment {
		url.push('#');
		url.push_str(frag);
	}
	url
}

/// Spine item metadata used to align search locators with `positions.json`.
#[derive(Debug, Clone)]
pub struct SpinePositionMeta {
	pub spine_index: usize,
	pub package_path: String,
	pub media_type: String,
	pub title: Option<String>,
	pub size: usize,
	pub position: u32,
	pub total_progression: f64,
}

/// Enumerate spine metadata from any open [`OpenPublication`].
pub fn enumerate_spine_for_publication(
	publication: &mut dyn OpenPublication,
) -> Result<Vec<SpinePositionMeta>, ReadiumError> {
	struct RawItem {
		spine_index: usize,
		package_path: String,
		media_type: String,
		title: Option<String>,
		size: usize,
	}

	let spine = publication.spine()?;
	let mut items = Vec::with_capacity(spine.len());

	for item in spine {
		let Some(package_path) = item.package_path else {
			tracing::warn!(
				page = item.spine_index,
				spine_idref = %item.idref,
				"Spine item not found in resources! Skipping for positions."
			);
			continue;
		};

		let size = publication
			.search_weight(item.spine_index)
			.or_else(|| publication.position_weight(item.spine_index))
			.unwrap_or(1000);

		items.push(RawItem {
			spine_index: item.spine_index,
			package_path,
			media_type: item.media_type,
			title: item.title,
			size,
		});
	}

	let total_size: usize = items.iter().map(|p| p.size).sum::<usize>().max(1);
	let mut cumulative_size: usize = 0;

	Ok(items
		.into_iter()
		.enumerate()
		.map(|(ordinal, item)| {
			let total_progression = cumulative_size as f64 / total_size as f64;
			cumulative_size += item.size;
			SpinePositionMeta {
				spine_index: item.spine_index,
				package_path: item.package_path,
				media_type: item.media_type,
				title: item.title,
				size: item.size,
				position: (ordinal + 1) as u32,
				total_progression,
			}
		})
		.collect())
}

#[cfg(test)]
mod tests {
	use super::*;
	use ::tests::fixtures::get_test_epub_path;
	use models::shared::readium::RWPM_CONTEXT;
	use std::{fs::File, io::Write};

	#[derive(Default)]
	struct TestEpubOptions<'a> {
		/// Value of `<spine page-progression-direction="...">`, if any.
		progression: Option<&'a str>,
		/// Emit the spine as a prefixed `<opf:spine>` element.
		prefixed_spine: bool,
		/// Emit a legacy `<meta name="direction" content="...">` entry.
		legacy_direction_meta: Option<&'a str>,
	}

	/// Build a minimal EPUB 3 with a single chapter and the given
	/// `page-progression-direction` on its spine.
	fn write_test_epub(path: &std::path::Path, options: TestEpubOptions<'_>) {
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

		zip.finish().expect("finish zip");
	}

	fn assert_progression(options: TestEpubOptions<'_>, expected: &str) {
		let temp = tempfile::tempdir().expect("tempdir");
		let path = temp.path().join("book.epub");
		write_test_epub(&path, options);

		let generator = ReadiumManifestGenerator::new(
			path.to_string_lossy().to_string(),
			"https://example.com/api/v2/epub/book-1",
		);
		let manifest = generator.generate_manifest().expect("manifest");

		assert_eq!(
			manifest.metadata.reading_progression.as_deref(),
			Some(expected)
		);
	}

	#[test]
	fn test_reading_progression_from_spine_rtl() {
		assert_progression(
			TestEpubOptions {
				progression: Some("rtl"),
				..TestEpubOptions::default()
			},
			"rtl",
		);
	}

	#[test]
	fn test_reading_progression_from_prefixed_spine_rtl() {
		assert_progression(
			TestEpubOptions {
				progression: Some("rtl"),
				prefixed_spine: true,
				..TestEpubOptions::default()
			},
			"rtl",
		);
	}

	#[test]
	fn test_reading_progression_defaults_to_ltr_without_spine_attribute() {
		assert_progression(
			TestEpubOptions {
				progression: None,
				..TestEpubOptions::default()
			},
			"ltr",
		);
	}

	#[test]
	fn test_reading_progression_spine_default_falls_back_to_ltr() {
		assert_progression(
			TestEpubOptions {
				progression: Some("default"),
				..TestEpubOptions::default()
			},
			"ltr",
		);
	}

	#[test]
	fn test_reading_progression_spine_default_uses_legacy_direction_meta() {
		assert_progression(
			TestEpubOptions {
				progression: Some("default"),
				legacy_direction_meta: Some("rtl"),
				..TestEpubOptions::default()
			},
			"rtl",
		);
	}

	#[test]
	fn test_reading_progression_falls_back_to_legacy_direction_meta() {
		assert_progression(
			TestEpubOptions {
				progression: None,
				legacy_direction_meta: Some("rtl"),
				..TestEpubOptions::default()
			},
			"rtl",
		);
	}

	#[test]
	fn test_reading_progression_spine_wins_over_legacy_direction_meta() {
		assert_progression(
			TestEpubOptions {
				progression: Some("ltr"),
				legacy_direction_meta: Some("rtl"),
				..TestEpubOptions::default()
			},
			"ltr",
		);
	}

	#[test]
	fn test_existing_fixture_reading_progression_is_ltr() {
		let generator = ReadiumManifestGenerator::new(
			get_test_epub_path(),
			"https://example.com/api/v2/epub/book-1",
		);
		let manifest = generator.generate_manifest().expect("manifest");

		assert_eq!(
			manifest.metadata.reading_progression.as_deref(),
			Some("ltr"),
			"fixture spine has no page-progression-direction, manifest should stay ltr"
		);
	}

	#[test]
	fn test_rwpm_link_builder() {
		let link = RWPMLinkBuilder::default()
			.href("/test.html")
			.media_type("text/html")
			.title("Test")
			.rel(vec!["self".to_string()])
			.build()
			.unwrap();

		assert_eq!(link.href, "/test.html");
		assert_eq!(link.media_type, Some("text/html".to_string()));
		assert_eq!(link.title, Some("Test".to_string()));
		assert_eq!(link.rel, Some(vec!["self".to_string()]));
		assert!(link.children.is_empty());
	}

	#[test]
	fn test_rwpm_link_children_builder() {
		let child = RWPMLinkBuilder::default()
			.href("/child.xhtml")
			.media_type("application/xhtml+xml")
			.title("Child")
			.build()
			.unwrap();
		let parent = RWPMLinkBuilder::default()
			.href("/parent.xhtml")
			.media_type("application/xhtml+xml")
			.title("Parent")
			.children(vec![child])
			.build()
			.unwrap();

		assert_eq!(parent.children.len(), 1);
		assert_eq!(parent.children[0].title, Some("Child".to_string()));
	}

	#[test]
	fn test_manifest_serialization() {
		let metadata = RWPMMetadataBuilder::default()
			.title("Test Book")
			.author(vec!["Author".to_string()])
			.build()
			.unwrap();
		let manifest = RWPManifestBuilder::default()
			.metadata(metadata)
			.links(vec![
				RWPMLinkBuilder::default()
					.href("/manifest.json")
					.media_type("application/webpub+json")
					.rel(vec!["self".to_string()])
					.build()
					.unwrap(),
			])
			.reading_order(vec![
				RWPMLinkBuilder::default()
					.href("/chapter1.xhtml")
					.media_type("application/xhtml+xml")
					.title("Chapter 1")
					.build()
					.unwrap(),
			])
			.build()
			.unwrap();

		let json = serde_json::to_string(&manifest).unwrap();
		assert!(json.contains("Test Book"));
		assert!(json.contains("@context"));
		assert!(json.contains("readingOrder"));
	}

	#[test]
	fn test_manifest_serialization_nested_toc() {
		let child = RWPMLinkBuilder::default()
			.href("/OEBPS/ch1.xhtml")
			.media_type("application/xhtml+xml")
			.title("Chapter 1")
			.build()
			.unwrap();
		let parent = RWPMLinkBuilder::default()
			.href("/OEBPS/volume1.xhtml")
			.media_type("application/xhtml+xml")
			.title("Volume 1")
			.children(vec![child])
			.build()
			.unwrap();
		let manifest = RWPManifestBuilder::default()
			.metadata(
				RWPMMetadataBuilder::default()
					.title("Test Book")
					.build()
					.unwrap(),
			)
			.toc(vec![parent])
			.build()
			.unwrap();

		let json = serde_json::to_string(&manifest).unwrap();
		assert!(json.contains("Volume 1"));
		assert!(json.contains("Chapter 1"));
		assert!(
			json.contains("\"children\":["),
			"toc children should be serialized"
		);
	}

	#[test]
	fn test_resource_url_percent_encodes_segments() {
		let generator = ReadiumManifestGenerator::new(
			"/tmp/book.epub",
			"https://example.com/api/v2/epub/abc",
		);

		assert_eq!(
			generator.resource_url("OEBPS/My Chapter.xhtml"),
			"https://example.com/api/v2/epub/abc/resource/OEBPS/My%20Chapter.xhtml"
		);
		assert_eq!(
			generator.resource_url("/OEBPS/ch1.xhtml#frag"),
			"https://example.com/api/v2/epub/abc/resource/OEBPS/ch1.xhtml#frag"
		);
	}

	#[test]
	fn test_generate_manifest_from_fixture() {
		let path = get_test_epub_path();
		let base = "https://example.com/api/v2/epub/book-1";
		let generator = ReadiumManifestGenerator::new(&path, base);
		let manifest = generator.generate_manifest().expect("manifest");

		assert_eq!(manifest.context, RWPM_CONTEXT);
		assert!(!manifest.reading_order.is_empty());
		assert!(
			manifest.links.iter().any(|link| {
				link.rel
					.as_ref()
					.is_some_and(|rels| rels.iter().any(|r| r == "self"))
					&& link.href.ends_with("/manifest.json")
			}),
			"expected self link to manifest.json"
		);
		assert!(
			manifest.links.iter().any(|link| {
				link.media_type.as_deref()
					== Some("application/vnd.readium.position-list+json")
					&& link.href.ends_with("/positions.json")
			}),
			"expected positions list link for Readium Web"
		);

		let first = &manifest.reading_order[0];
		assert!(
			first.href.contains("/resource/"),
			"readingOrder href should point at resource route: {}",
			first.href
		);
		assert!(first.href.starts_with(base));

		assert!(
			manifest
				.resources
				.iter()
				.any(|r| r.href.contains("/resource/")),
			"expected non-spine resources with resource hrefs"
		);
	}

	#[test]
	fn test_generate_positions_from_fixture() {
		let path = get_test_epub_path();
		let base = "https://example.com/api/v2/epub/book-1";
		let generator = ReadiumManifestGenerator::new(&path, base);
		let positions = generator.generate_positions().expect("positions");

		assert!(positions.total >= 1);
		assert_eq!(positions.total as usize, positions.positions.len());
		assert!(positions.positions[0].href.contains("/resource/"));
		assert_eq!(positions.positions[0].locations.position, 1);
	}
}
