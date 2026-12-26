use std::{
	collections::HashMap,
	io::Read,
	path::{Path, PathBuf},
};

use futures::future::BoxFuture;
use models::shared::{
	enums::OrganizationMode,
	format::{FormatCapabilities, SupportedFormat},
};
use tokio_util::sync::CancellationToken;

use crate::{
	config::StumpConfig,
	fs_utils::ContentType,
	media::processor::{
		AnalyzedPage, GeneratedFileHashes, MediaProcessorOptions, ProcessedMediaFile,
		error::MediaProcessorError, generate_hashes_with,
	},
	metadata::ProcessedMediaMetadata,
	readium::{EpubSearchError, ReadiumError},
};

const UPLOAD_MAGIC_SAMPLE_BYTES: usize = 128;

/// Static metadata and capability declaration for a registered media format.
#[derive(Debug, Clone, Copy)]
pub struct FormatDescriptor {
	/// Stable machine identifier (e.g., `"epub"`, `"pdf"`, `"zip"`, `"rar"`).
	pub id: &'static str,
	/// Human-friendly display name for client UIs.
	pub display_name: &'static str,
	/// Lowercase extensions without a leading dot (e.g., `"cbz"`, `"epub"`, `"pdf"`).
	pub extensions: &'static [&'static str],
	/// Lowercase extensions allowed for user uploads (subset of `extensions`).
	pub upload_extensions: &'static [&'static str],
	/// Primary [`ContentType`] representing this format.
	pub content_type: ContentType,
	/// Generic container [`ContentType`]s that should fall back to this handler during misnamed-file recovery.
	pub fallback_content_types: &'static [ContentType],
	/// Allowed MIME types returned by magic-byte sniffing during file upload validation.
	pub accepted_upload_mimes: &'static [&'static str],
	/// Declarative feature and UI capability flags.
	pub capabilities: FormatCapabilities,
}

impl FormatDescriptor {
	/// Convert this static descriptor into a GraphQL/API [`SupportedFormat`].
	pub fn to_supported_format(&self) -> SupportedFormat {
		SupportedFormat {
			id: self.id.to_string(),
			display_name: self.display_name.to_string(),
			extensions: self
				.extensions
				.iter()
				.map(|ext| (*ext).to_string())
				.collect(),
			mime_type: self.content_type.mime_type(),
			upload_accept_mimes: self
				.accepted_upload_mimes
				.iter()
				.map(|mime| (*mime).to_string())
				.collect(),
			capabilities: self.capabilities,
		}
	}

	/// Returns `true` when `file_name` ends with `.{ext}` (case-insensitive) for any
	/// registered extension while ignoring extension-only dotfiles such as `.epub` or
	/// `subdir/.epub`, and without trimming surrounding whitespace.
	pub fn matches_file_name(&self, file_name: &str) -> bool {
		matches_extension_list(file_name, self.extensions)
	}

	/// Returns `true` when `file_name` matches an extension permitted for user uploads.
	pub fn matches_upload_file_name(&self, file_name: &str) -> bool {
		matches_extension_list(file_name, self.upload_extensions)
	}

	/// Returns `true` when `sniffed` matches a generic container fallback declared by this format.
	pub fn matches_fallback_content_type(&self, sniffed: ContentType) -> bool {
		self.fallback_content_types.contains(&sniffed)
	}

	/// Returns `true` when `sniffed` matches this format's primary MIME or is its container parent.
	pub fn matches_sniffed(&self, sniffed: ContentType) -> bool {
		sniffed == self.content_type || self.content_type.is_subtype_of(sniffed)
	}
}

pub(crate) fn matches_extension_list(file_name: &str, extensions: &[&str]) -> bool {
	if file_name.ends_with(['/', '\\']) {
		return false;
	}
	let Some(base_name) = file_name.rsplit(['/', '\\']).next() else {
		return false;
	};
	extensions.iter().any(|ext| {
		let suffix_len = ext.len();
		if base_name.len() <= suffix_len + 1 {
			return false;
		}
		let split_idx = base_name.len() - suffix_len;
		if !base_name.is_char_boundary(split_idx) {
			return false;
		}
		let (stem, suffix) = base_name.split_at(split_idx);
		stem.ends_with('.') && suffix.eq_ignore_ascii_case(ext)
	})
}

/// Object-safe combination of `Read + Seek` for upload validation.
pub trait ReadSeek: std::io::Read + std::io::Seek {}

impl<T: std::io::Read + std::io::Seek + ?Sized> ReadSeek for T {}

/// Base capability contract implemented by every supported media format.
pub trait MediaFormatHandler: Send + Sync + 'static {
	/// Static descriptor and capability flags for this format.
	fn descriptor(&self) -> &'static FormatDescriptor;

	/// Returns `true` if `file_name` and optional sniffed MIME belong to this format.
	fn matches_file(&self, file_name: &str, sniffed: Option<ContentType>) -> bool {
		let desc = self.descriptor();
		if !desc.matches_file_name(file_name) {
			return false;
		}
		match sniffed {
			Some(ct) if ct != ContentType::UNKNOWN => desc.matches_sniffed(ct),
			_ => true,
		}
	}

	/// Validate a seekable uploaded book file against extension and magic-byte rules.
	fn validate_upload(
		&self,
		file_name: &str,
		reader: &mut dyn ReadSeek,
	) -> Result<(), MediaProcessorError> {
		let mut sample = Vec::with_capacity(UPLOAD_MAGIC_SAMPLE_BYTES);
		reader
			.take(UPLOAD_MAGIC_SAMPLE_BYTES as u64)
			.read_to_end(&mut sample)?;
		reader.rewind()?;
		validate_magic_bytes(file_name, &sample, self.descriptor().accepted_upload_mimes)
	}

	/// Validate a streaming uploaded entry (such as inside a series `.zip` archive).
	fn validate_upload_stream(
		&self,
		file_name: &str,
		reader: &mut dyn std::io::Read,
	) -> Result<(), MediaProcessorError> {
		let mut sample = Vec::with_capacity(UPLOAD_MAGIC_SAMPLE_BYTES);
		reader
			.take(UPLOAD_MAGIC_SAMPLE_BYTES as u64)
			.read_to_end(&mut sample)?;
		validate_magic_bytes(file_name, &sample, self.descriptor().accepted_upload_mimes)
	}

	/// Generate a Stump-specific deduplication hash for the media file.
	fn generate_stump_hash(&self, path: &Path) -> Result<String, MediaProcessorError>;

	/// Generate enabled Stump and KOReader hashes for the media file.
	fn generate_hashes(
		&self,
		path: &Path,
		options: &MediaProcessorOptions,
	) -> Result<GeneratedFileHashes, MediaProcessorError> {
		generate_hashes_with(path, options, |p| self.generate_stump_hash(p))
	}

	/// Extract metadata from the media file without running a full page/hash scan.
	fn process_metadata(
		&self,
		path: &Path,
		organization_mode: OrganizationMode,
		config: &StumpConfig,
	) -> Result<Option<ProcessedMediaMetadata>, MediaProcessorError>;

	/// Process a media file during library scanning to compute hashes, metadata, and page counts.
	fn process(
		&self,
		path: &Path,
		options: &MediaProcessorOptions,
		config: &StumpConfig,
	) -> Result<ProcessedMediaFile, MediaProcessorError>;

	/// Extract the primary cover image (if any) independently of discrete page indexing.
	fn extract_cover(
		&self,
		path: &Path,
		config: &StumpConfig,
	) -> Result<Option<(ContentType, Vec<u8>)>, MediaProcessorError>;

	/// Resolve the MIME content type of the primary cover image without reading full image bytes when avoidable.
	fn cover_content_type(
		&self,
		path: &Path,
		config: &StumpConfig,
	) -> Result<Option<ContentType>, MediaProcessorError> {
		Ok(self.extract_cover(path, config)?.map(|(ct, _)| ct))
	}

	/// Paged image reading capability, when the format exposes indexed visual pages.
	fn as_paged(&self) -> Option<&dyn PagedMediaReader> {
		None
	}

	/// Reflowable Readium publication capability, when the format exposes a spine/TOC/resource tree.
	fn as_publication(&self) -> Option<&dyn PublicationSource> {
		None
	}
}

pub(crate) fn validate_magic_bytes(
	file_name: &str,
	sample: &[u8],
	accepted_mimes: &[&str],
) -> Result<(), MediaProcessorError> {
	let inferred_type = infer::get(sample)
		.ok_or_else(|| {
			MediaProcessorError::UnsupportedFile(format!(
				"Unable to infer type for file {file_name}"
			))
		})?
		.mime_type();

	if !accepted_mimes.contains(&inferred_type) {
		return Err(MediaProcessorError::UnsupportedFile(format!(
			"File {file_name} has a disallowed mime type: {inferred_type}, permitted types are: {accepted_mimes:?}"
		)));
	}

	Ok(())
}

/// Boxed future returned by asynchronous page-reading fast paths.
pub type AsyncPageFuture =
	BoxFuture<'static, Result<(ContentType, Vec<u8>), MediaProcessorError>>;

/// Optional capability for formats made of discrete indexed visual pages (CBZ, CBR, PDF).
pub trait PagedMediaReader: Send + Sync + 'static {
	/// Render or extract the raw bytes and MIME content type of a 1-based page.
	fn get_page(
		&self,
		path: &Path,
		page: i32,
		config: &StumpConfig,
	) -> Result<(ContentType, Vec<u8>), MediaProcessorError>;

	/// Optional async fast path (e.g., on-disk cache check + adjacent prerender scheduling).
	fn try_read_page_async(
		&self,
		_path: PathBuf,
		_page: i32,
		_config: StumpConfig,
	) -> Option<AsyncPageFuture> {
		None
	}

	/// Count total discrete visual pages in the file.
	fn get_page_count(
		&self,
		path: &Path,
		config: &StumpConfig,
	) -> Result<i32, MediaProcessorError>;

	/// Resolve image content types for specific 1-based page numbers.
	fn get_page_content_types(
		&self,
		path: &Path,
		pages: &[i32],
		config: &StumpConfig,
	) -> Result<HashMap<i32, ContentType>, MediaProcessorError>;

	/// Measure page dimensions and content type without fully decoding rasterized buffers when avoidable.
	fn analyze_page(
		&self,
		path: &Path,
		page: i32,
		config: &StumpConfig,
	) -> Result<AnalyzedPage, MediaProcessorError>;
}

/// Publication-level bibliographic metadata exposed by Readium-capable formats.
#[derive(Debug, Clone, Default)]
pub struct PublicationMetadata {
	pub title: Option<String>,
	pub identifier: Option<String>,
	pub authors: Vec<String>,
	pub publisher: Option<String>,
	pub language: Option<String>,
	pub published: Option<String>,
	pub modified: Option<String>,
	pub description: Option<String>,
	pub number_of_pages: Option<u32>,
	pub reading_progression: String,
}

/// A single entry in a Readium publication's spine coordinate system.
#[derive(Debug, Clone)]
pub struct PublicationSpineItem {
	/// 0-based spine ordinal used as the stable search cursor coordinate.
	pub spine_index: usize,
	/// OPF/package item identifier (`idref`).
	pub idref: String,
	/// Manifest resource `id` when present.
	pub id: Option<String>,
	/// Resolved package-relative path (`None` when the spine references a missing manifest item).
	pub package_path: Option<String>,
	/// MIME type string (e.g., `"application/xhtml+xml"`).
	pub media_type: String,
	/// Optional TOC label matching this spine item.
	pub title: Option<String>,
	pub linear: bool,
	pub properties: Option<String>,
}

/// Resource entry inside a reflowable publication package.
#[derive(Debug, Clone)]
pub struct PublicationResource {
	pub id: String,
	pub package_path: String,
	pub media_type: String,
	pub properties: Option<String>,
	pub is_spine_item: bool,
}

/// Recursive table-of-contents node inside a publication.
#[derive(Debug, Clone)]
pub struct PublicationTocEntry {
	pub label: String,
	pub href: String,
	pub media_type: Option<String>,
	pub play_order: u32,
	pub children: Vec<PublicationTocEntry>,
}

/// Package structure metadata used by GraphQL's `Epub` type.
#[derive(Debug, Clone, Default)]
pub struct PublicationRootInfo {
	pub root_base: String,
	pub root_file: String,
	pub extra_css: Vec<String>,
	pub raw_metadata: HashMap<String, Vec<String>>,
}

/// Bytes and MIME media type returned when streaming a publication resource.
#[derive(Debug, Clone)]
pub struct PublicationResourceData {
	pub media_type: String,
	pub bytes: Vec<u8>,
}

/// Aggregated structural outline loaded for GraphQL `Epub` / `Media.ebook`.
#[derive(Debug, Clone)]
pub struct PublicationOutline {
	pub spine: Vec<PublicationSpineItem>,
	pub resources: Vec<PublicationResource>,
	pub toc: Vec<PublicationTocEntry>,
	pub root_info: PublicationRootInfo,
}

impl PublicationOutline {
	/// Collect a publication's outline cleanly from an opened [`OpenPublication`].
	pub fn from_open(
		publication: &mut dyn OpenPublication,
	) -> Result<Self, ReadiumError> {
		let spine = publication.spine()?;
		let resources = publication.resources()?;
		let toc = publication.toc()?;
		let root_info = publication.root_info()?;

		Ok(Self {
			spine,
			resources,
			toc,
			root_info,
		})
	}
}

/// Bounded plain-text extraction outcome for a single spine item during search.
#[derive(Debug, Clone)]
pub enum SpineSearchText {
	/// Searchable normalized plain text alongside the raw byte count consumed.
	Text { plain: String, bytes_scanned: usize },
	/// Non-searchable, missing, or empty spine item; skip cleanly without truncating.
	Skip,
	/// Oversized or unreadable spine item skipped with `truncated = true`.
	TruncatedSkip,
	/// Reading this item would exceed the per-request byte budget; emit continuation cursor.
	BudgetExceeded,
}

/// Factory capability for reflowable formats that can be opened as a Readium publication.
pub trait PublicationSource: Send + Sync + 'static {
	/// Open a publication at `path` for Readium manifest generation, streaming, or search.
	fn open(&self, path: &Path) -> Result<Box<dyn OpenPublication>, ReadiumError>;
}

/// Format-agnostic Readium publication session used by RWPM generation, resource streaming, and search.
pub trait OpenPublication: Send {
	/// Fallback title when embedded metadata omits a title.
	fn fallback_title(&self) -> String;

	/// Structured bibliographic metadata + resolved reading progression (`"ltr"` / `"rtl"`).
	fn metadata(&mut self) -> Result<PublicationMetadata, ReadiumError>;

	/// Total raw spine count in cursor coordinate space.
	fn raw_spine_len(&self) -> usize;

	/// Spine entries in OPF/reading order.
	fn spine(&mut self) -> Result<Vec<PublicationSpineItem>, ReadiumError>;

	/// All packaged resources declared by the publication.
	fn resources(&mut self) -> Result<Vec<PublicationResource>, ReadiumError>;

	/// Hierarchical table of contents entries.
	fn toc(&mut self) -> Result<Vec<PublicationTocEntry>, ReadiumError>;

	/// Package root paths, extra CSS links, and raw key-value metadata for GraphQL queries.
	fn root_info(&mut self) -> Result<PublicationRootInfo, ReadiumError>;

	/// Read a normalized package-relative resource path.
	fn read_resource(
		&mut self,
		normalized_path: &str,
	) -> Result<PublicationResourceData, ReadiumError>;

	/// Optional size weight for `spine_index` used in ADE/Readium position chunking.
	fn position_weight(&mut self, _spine_index: usize) -> Option<usize> {
		None
	}

	/// Optional search byte weight for `spine_index` used in proportional position calculation.
	fn search_weight(&mut self, _spine_index: usize) -> Option<usize> {
		None
	}

	/// Read bounded searchable plain text for `spine_index`, respecting byte budgets and cancellation.
	fn read_spine_searchable_text(
		&mut self,
		spine_index: usize,
		remaining_byte_budget: usize,
		max_item_bytes: usize,
		cancel: &CancellationToken,
	) -> Result<SpineSearchText, EpubSearchError>;
}
