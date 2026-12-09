use std::{
	collections::HashMap,
	path::{Path, PathBuf},
};

use models::shared::{
	enums::OrganizationMode,
	format::{FormatCapabilities, ProgressModel, ReaderEngine, ThumbnailCapability},
};

use crate::{
	config::StumpConfig,
	fs_utils::ContentType,
	media::{
		format::{
			AsyncPageFuture, FormatDescriptor, MediaFormatHandler, PagedMediaReader,
		},
		processor::{
			AnalyzedPage, MediaProcessorOptions, ProcessedMediaFile,
			error::MediaProcessorError,
			pdf::{self, PdfProcessor},
		},
	},
	metadata::ProcessedMediaMetadata,
};

/// Format handler for PDF documents.
pub struct PdfFormat;

const DESCRIPTOR: FormatDescriptor = FormatDescriptor {
	id: "pdf",
	display_name: "PDF",
	extensions: &["pdf"],
	upload_extensions: &["pdf"],
	content_type: ContentType::PDF,
	fallback_content_types: &[],
	accepted_upload_mimes: &["application/pdf"],
	capabilities: FormatCapabilities {
		default_reader: Some(ReaderEngine::ImagePaged),
		supports_native_viewer: true,
		progress_model: ProgressModel::Paged,
		thumbnail: ThumbnailCapability::AnyPage,
		supports_page_analysis: true,
		supports_readium: false,
		supports_search: false,
		supports_opds_pse: true,
		supports_kobo_sync: false,
	},
};

impl MediaFormatHandler for PdfFormat {
	fn descriptor(&self) -> &'static FormatDescriptor {
		&DESCRIPTOR
	}

	fn generate_stump_hash(&self, path: &Path) -> Result<String, MediaProcessorError> {
		PdfProcessor::generate_stump_hash_for_path(path)
	}

	fn process_metadata(
		&self,
		path: &Path,
		organization_mode: OrganizationMode,
		config: &StumpConfig,
	) -> Result<Option<ProcessedMediaMetadata>, MediaProcessorError> {
		PdfProcessor::new(config).process_metadata(path, organization_mode)
	}

	fn process(
		&self,
		path: &Path,
		options: &MediaProcessorOptions,
		config: &StumpConfig,
	) -> Result<ProcessedMediaFile, MediaProcessorError> {
		PdfProcessor::new(config).process(path, options.clone())
	}

	fn extract_cover(
		&self,
		path: &Path,
		config: &StumpConfig,
	) -> Result<Option<(ContentType, Vec<u8>)>, MediaProcessorError> {
		let cover_result = if config.pdf_prerender_range == 0 {
			PdfProcessor::new(config).get_page(path, 1)
		} else {
			let adjusted_config = StumpConfig {
				pdf_prerender_range: 0,
				..config.clone()
			};
			PdfProcessor::new(&adjusted_config).get_page(path, 1)
		};
		match cover_result {
			Ok(cover) => Ok(Some(cover)),
			Err(MediaProcessorError::PageNotFound) => Ok(None),
			Err(err) => Err(err),
		}
	}

	fn as_paged(&self) -> Option<&dyn PagedMediaReader> {
		Some(self)
	}
}

impl PagedMediaReader for PdfFormat {
	fn get_page(
		&self,
		path: &Path,
		page: i32,
		config: &StumpConfig,
	) -> Result<(ContentType, Vec<u8>), MediaProcessorError> {
		PdfProcessor::new(config).get_page(path, page)
	}

	fn try_read_page_async(
		&self,
		path: PathBuf,
		page: i32,
		config: StumpConfig,
	) -> Option<AsyncPageFuture> {
		Some(Box::pin(async move {
			pdf::get_page_async(&path, page, &config).await
		}))
	}

	fn get_page_count(
		&self,
		path: &Path,
		config: &StumpConfig,
	) -> Result<i32, MediaProcessorError> {
		PdfProcessor::new(config).get_page_count(path)
	}

	fn get_page_content_types(
		&self,
		path: &Path,
		pages: &[i32],
		config: &StumpConfig,
	) -> Result<HashMap<i32, ContentType>, MediaProcessorError> {
		PdfProcessor::new(config).get_page_content_types(path, pages.to_vec())
	}

	fn analyze_page(
		&self,
		path: &Path,
		page: i32,
		config: &StumpConfig,
	) -> Result<AnalyzedPage, MediaProcessorError> {
		PdfProcessor::new(config).analyze_page(path, page)
	}
}
