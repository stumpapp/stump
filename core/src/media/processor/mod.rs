use std::{
	collections::HashMap,
	path::{Path, PathBuf},
};

use models::{
	entity::library_config,
	shared::{enums::OrganizationMode, format::ThumbnailCapability},
};
use tokio::task::spawn_blocking;

use crate::{
	config::StumpConfig,
	fs_utils::{ContentType, hash::generate_koreader_hash},
	media::{
		format::{MediaFormatHandler, detect_path_async},
		processor::error::MediaProcessorError,
	},
	metadata::ProcessedMediaMetadata,
};

pub mod epub;
pub mod error;
pub(crate) mod pdf;
pub(crate) mod rar;
pub(crate) mod zip;

pub use epub::{EpubProcessor, get_cover, get_resource_by_path};

/// A struct representing the dimensions and content type of a single analyzed page
#[derive(Debug, Clone)]
pub struct AnalyzedPage {
	pub width: u32,
	pub height: u32,
	pub content_type: ContentType,
}

/// A struct representing the options for processing a media file. This is a subset of [`LibraryConfig`]
/// and is used to pass options to registered [`MediaFormatHandler`] implementations.
#[derive(Debug, Default, Clone)]
pub struct MediaProcessorOptions {
	/// Whether to convert RAR files to ZIP files after processing
	pub convert_rar_to_zip: bool,
	/// Whether to delete the source file after converting it, if [MediaProcessorOptions::convert_rar_to_zip] is true
	pub delete_conversion_source: bool,
	/// Whether to generate a file hash for the file
	pub generate_file_hashes: bool,
	/// Whether to process metadata for the file
	pub process_metadata: bool,
	pub organization_mode: OrganizationMode,
	/// Whether to generate a hash for the file that is compatible with KOReader
	pub generate_koreader_hashes: bool,
	/// The directory to use whenever a temporary file is needed, e.g. when converting
	/// a RAR file to a ZIP
	pub cache_directory: PathBuf,
}

impl MediaProcessorOptions {
	pub fn new(
		library_config: &library_config::Model,
		core_config: &StumpConfig,
	) -> Self {
		Self {
			convert_rar_to_zip: library_config.convert_rar_to_zip,
			delete_conversion_source: library_config.hard_delete_conversions,
			generate_file_hashes: library_config.generate_file_hashes,
			process_metadata: library_config.process_metadata
				|| library_config.organization_mode == OrganizationMode::Metadata,
			organization_mode: library_config.organization_mode,
			generate_koreader_hashes: library_config.generate_koreader_hashes,
			cache_directory: core_config.cache_directory(),
		}
	}
}

#[derive(Debug, Clone, Default)]
pub struct GeneratedFileHashes {
	pub stump: Option<String>,
	pub koreader: Option<String>,
}

/// Shared hash generator used by [`MediaFormatHandler::generate_hashes`] and format processors.
pub(crate) fn generate_hashes_with<F>(
	path: &Path,
	options: &MediaProcessorOptions,
	stump_hash_fn: F,
) -> Result<GeneratedFileHashes, MediaProcessorError>
where
	F: FnOnce(&Path) -> Result<String, MediaProcessorError>,
{
	let stump = options
		.generate_file_hashes
		.then(|| stump_hash_fn(path))
		.transpose()?;
	let koreader = options
		.generate_koreader_hashes
		.then(|| generate_koreader_hash(path).map_err(MediaProcessorError::from))
		.transpose()?;

	Ok(GeneratedFileHashes { stump, koreader })
}

/// Struct representing a processed file. This is the output of [`MediaFormatHandler::process`].
#[derive(Debug)]
pub struct ProcessedMediaFile {
	pub path: PathBuf,
	pub hash: Option<String>,
	pub koreader_hash: Option<String>,
	pub metadata: Option<ProcessedMediaMetadata>,
	pub pages: i32,
}

async fn resolve_handler(
	path: &Path,
) -> Result<&'static dyn MediaFormatHandler, MediaProcessorError> {
	detect_path_async(path)
		.await
		.ok_or_else(|| MediaProcessorError::UnsupportedFile(path.display().to_string()))
}

#[tracing::instrument(err, fields(path = %path.as_ref().display()))]
pub async fn process_file(
	path: impl AsRef<Path>,
	options: MediaProcessorOptions,
	config: &StumpConfig,
) -> Result<ProcessedMediaFile, MediaProcessorError> {
	let path = path.as_ref().to_path_buf();
	let handler = resolve_handler(&path).await?;
	let config = config.clone();
	spawn_blocking(move || handler.process(&path, &options, &config)).await?
}

#[tracing::instrument(err, fields(path = %path.as_ref().display()))]
pub async fn process_metadata(
	path: impl AsRef<Path>,
	organization_mode: OrganizationMode,
	config: &StumpConfig,
) -> Result<Option<ProcessedMediaMetadata>, MediaProcessorError> {
	let path = path.as_ref().to_path_buf();
	let handler = resolve_handler(&path).await?;
	let config = config.clone();
	spawn_blocking(move || handler.process_metadata(&path, organization_mode, &config))
		.await?
}

#[tracing::instrument(err, fields(path = %path.as_ref().display()))]
pub async fn generate_hashes(
	path: impl AsRef<Path>,
	options: MediaProcessorOptions,
	_config: &StumpConfig,
) -> Result<GeneratedFileHashes, MediaProcessorError> {
	let path = path.as_ref().to_path_buf();
	let handler = resolve_handler(&path).await?;
	spawn_blocking(move || handler.generate_hashes(&path, &options)).await?
}

/// Extract the primary cover image (if any) using the registered format handler.
#[tracing::instrument(err, fields(path = %path.as_ref().display()))]
pub async fn extract_cover(
	path: impl AsRef<Path>,
	config: &StumpConfig,
) -> Result<Option<(ContentType, Vec<u8>)>, MediaProcessorError> {
	let path = path.as_ref().to_path_buf();
	let handler = resolve_handler(&path).await?;
	let config = config.clone();
	spawn_blocking(move || handler.extract_cover(&path, &config)).await?
}

#[tracing::instrument(err, fields(path = %path.as_ref().display()))]
pub async fn get_page(
	path: impl AsRef<Path>,
	page: i32,
	config: &StumpConfig,
) -> Result<(ContentType, Vec<u8>), MediaProcessorError> {
	let path = path.as_ref().to_path_buf();
	let handler = resolve_handler(&path).await?;

	if let Some(paged) = handler.as_paged() {
		if let Some(async_fut) =
			paged.try_read_page_async(path.clone(), page, config.clone())
		{
			return async_fut.await;
		}
		let config = config.clone();
		return spawn_blocking(move || paged.get_page(&path, page, &config)).await?;
	}

	if page == 1
		&& handler.descriptor().capabilities.thumbnail == ThumbnailCapability::CoverOnly
	{
		let config = config.clone();
		return spawn_blocking(move || handler.extract_cover(&path, &config))
			.await??
			.ok_or(MediaProcessorError::CoverNotFound);
	}

	Err(MediaProcessorError::UnsupportedFile(
		path.display().to_string(),
	))
}

#[tracing::instrument(err, fields(path = %path.as_ref().display()))]
pub async fn get_page_count(
	path: impl AsRef<Path>,
	config: &StumpConfig,
) -> Result<i32, MediaProcessorError> {
	let path = path.as_ref().to_path_buf();
	let handler = resolve_handler(&path).await?;
	let paged = handler.as_paged().ok_or_else(|| {
		MediaProcessorError::UnsupportedFile(path.display().to_string())
	})?;
	let config = config.clone();
	spawn_blocking(move || paged.get_page_count(&path, &config)).await?
}

#[tracing::instrument(err, fields(path = %path.as_ref().display()))]
pub async fn get_content_types_for_pages(
	path: impl AsRef<Path>,
	pages: Vec<i32>,
	config: &StumpConfig,
) -> Result<HashMap<i32, ContentType>, MediaProcessorError> {
	let path = path.as_ref().to_path_buf();
	let handler = resolve_handler(&path).await?;

	if let Some(paged) = handler.as_paged() {
		let config = config.clone();
		return spawn_blocking(move || {
			paged.get_page_content_types(&path, &pages, &config)
		})
		.await?;
	}

	if handler.descriptor().capabilities.thumbnail == ThumbnailCapability::CoverOnly {
		if pages.is_empty() {
			return Ok(HashMap::new());
		}
		if pages.iter().all(|&page| page == 1) {
			let config = config.clone();
			let content_type =
				spawn_blocking(move || handler.cover_content_type(&path, &config))
					.await??
					.ok_or(MediaProcessorError::CoverNotFound)?;
			return Ok(HashMap::from([(1, content_type)]));
		}
	}

	Err(MediaProcessorError::UnsupportedFile(
		path.display().to_string(),
	))
}

#[tracing::instrument(err, fields(path = %path.as_ref().display()))]
pub async fn get_content_type_for_page(
	path: impl AsRef<Path>,
	page: i32,
	config: &StumpConfig,
) -> Result<ContentType, MediaProcessorError> {
	let content_types = get_content_types_for_pages(path, vec![page], config).await?;
	Ok(content_types
		.get(&page)
		.cloned()
		.unwrap_or(ContentType::UNKNOWN))
}

#[tracing::instrument(err, fields(path = %path.as_ref().display()))]
pub async fn analyze_page(
	path: impl AsRef<Path>,
	page: i32,
	config: &StumpConfig,
) -> Result<AnalyzedPage, MediaProcessorError> {
	let path = path.as_ref().to_path_buf();
	let handler = resolve_handler(&path).await?;
	let paged = handler.as_paged().ok_or_else(|| {
		MediaProcessorError::UnsupportedFile(path.display().to_string())
	})?;
	let config = config.clone();
	spawn_blocking(move || paged.analyze_page(&path, page, &config)).await?
}

#[cfg(test)]
mod tests {
	use super::*;

	#[tokio::test]
	async fn test_resolve_handler_unsupported() {
		let path = Path::new("/fake/path/to/file.txt");
		let error = resolve_handler(path).await.err().expect("Expected error");
		assert!(matches!(error, MediaProcessorError::UnsupportedFile(_)));
	}
}
