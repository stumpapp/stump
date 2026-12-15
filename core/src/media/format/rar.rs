use std::{collections::HashMap, path::Path};

use models::shared::{
	enums::OrganizationMode,
	format::{FormatCapabilities, ProgressModel, ReaderEngine, ThumbnailCapability},
};

use crate::{
	config::StumpConfig,
	fs_utils::ContentType,
	media::{
		format::{FormatDescriptor, MediaFormatHandler, PagedMediaReader},
		processor::{
			AnalyzedPage, MediaProcessorOptions, ProcessedMediaFile,
			error::MediaProcessorError, rar::RarProcessor,
		},
	},
	metadata::ProcessedMediaMetadata,
};

/// Format handler for RAR and CBR comic archives.
pub struct RarFormat;

const DESCRIPTOR: FormatDescriptor = FormatDescriptor {
	id: "rar",
	display_name: "CBR / RAR",
	extensions: &["cbr", "rar"],
	upload_extensions: &["cbr"],
	content_type: ContentType::COMIC_RAR,
	fallback_content_types: &[ContentType::RAR],
	accepted_upload_mimes: &["application/vnd.rar", "application/vnd.comicbook-rar"],
	capabilities: FormatCapabilities {
		default_reader: Some(ReaderEngine::ImagePaged),
		supports_native_viewer: false,
		progress_model: ProgressModel::Paged,
		thumbnail: ThumbnailCapability::AnyPage,
		supports_page_analysis: true,
		supports_readium: false,
		supports_search: false,
		supports_opds_pse: true,
		supports_kobo_sync: false,
	},
};

impl MediaFormatHandler for RarFormat {
	fn descriptor(&self) -> &'static FormatDescriptor {
		&DESCRIPTOR
	}

	fn generate_stump_hash(&self, path: &Path) -> Result<String, MediaProcessorError> {
		RarProcessor.generate_stump_hash(path)
	}

	fn process_metadata(
		&self,
		path: &Path,
		organization_mode: OrganizationMode,
		_config: &StumpConfig,
	) -> Result<Option<ProcessedMediaMetadata>, MediaProcessorError> {
		RarProcessor.process_metadata(path, organization_mode)
	}

	fn process(
		&self,
		path: &Path,
		options: &MediaProcessorOptions,
		_config: &StumpConfig,
	) -> Result<ProcessedMediaFile, MediaProcessorError> {
		RarProcessor.process(path, options.clone())
	}

	fn extract_cover(
		&self,
		path: &Path,
		_config: &StumpConfig,
	) -> Result<Option<(ContentType, Vec<u8>)>, MediaProcessorError> {
		match RarProcessor.get_page(path, 1) {
			Ok(cover) => Ok(Some(cover)),
			Err(
				MediaProcessorError::PageNotFound
				| MediaProcessorError::ArchiveEmpty
				| MediaProcessorError::CoverNotFound,
			) => Ok(None),
			Err(err) => Err(err),
		}
	}

	fn as_paged(&self) -> Option<&dyn PagedMediaReader> {
		Some(self)
	}
}

impl PagedMediaReader for RarFormat {
	fn get_page(
		&self,
		path: &Path,
		page: i32,
		_config: &StumpConfig,
	) -> Result<(ContentType, Vec<u8>), MediaProcessorError> {
		RarProcessor.get_page(path, page)
	}

	fn get_page_count(
		&self,
		path: &Path,
		_config: &StumpConfig,
	) -> Result<i32, MediaProcessorError> {
		RarProcessor.get_page_count(path)
	}

	fn get_page_content_types(
		&self,
		path: &Path,
		pages: &[i32],
		_config: &StumpConfig,
	) -> Result<HashMap<i32, ContentType>, MediaProcessorError> {
		RarProcessor.get_page_content_types(path, pages.to_vec())
	}

	fn analyze_page(
		&self,
		path: &Path,
		page: i32,
		_config: &StumpConfig,
	) -> Result<AnalyzedPage, MediaProcessorError> {
		RarProcessor.analyze_page(path, page)
	}
}
