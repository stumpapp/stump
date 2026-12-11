use async_graphql::{Enum, SimpleObject};
use serde::{Deserialize, Serialize};

/// The reader engine family used to present a media format in client UIs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReaderEngine {
	/// Page-by-page rasterized image reader (CBZ, CBR, PDF image stream).
	ImagePaged,
	/// Reflowable document reader powered by Readium Web Publications (EPUB, etc.).
	Reflowable,
	/// Native document viewer provided by the host platform/browser (e.g., native PDF).
	NativeDocument,
}

/// How thumbnails may be selected or generated for a media format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ThumbnailCapability {
	/// Any page index can be chosen or rendered as a thumbnail.
	AnyPage,
	/// Only the format's embedded cover (page 1) can be used for generated thumbnails.
	CoverOnly,
	/// Only user-uploaded custom thumbnails are supported.
	UploadOnly,
}

/// How reading progress is tracked and persisted for a media format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProgressModel {
	/// Discrete 1-based page numbers (`MediaProgressInput::Paged`).
	Paged,
	/// Continuous locator/progression coordinates (`MediaProgressInput::Epub`).
	Locator,
}

/// Declarative capability flags describing how Stump and its clients should handle a format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SimpleObject)]
pub struct FormatCapabilities {
	/// Default reader engine used when opening the media (`None` for unsupported formats).
	pub default_reader: Option<ReaderEngine>,
	/// Whether a native document viewer mode is also available (e.g., browser native PDF).
	pub supports_native_viewer: bool,
	/// Reading progress persistence model.
	pub progress_model: ProgressModel,
	/// Thumbnail selection and generation rules.
	pub thumbnail: ThumbnailCapability,
	/// Whether background page-dimension analysis applies to this format.
	pub supports_page_analysis: bool,
	/// Whether the format exposes Readium manifest/positions/resource endpoints.
	pub supports_readium: bool,
	/// Whether bounded whole-book text search is supported.
	pub supports_search: bool,
	/// Whether OPDS v1.2 Page Streaming Extension (PSE) links should be emitted.
	pub supports_opds_pse: bool,
	/// Whether this format participates in Kobo library sync.
	pub supports_kobo_sync: bool,
}

impl FormatCapabilities {
	/// Conservative capability defaults for unrecognized or custom file extensions.
	pub const fn unknown() -> Self {
		Self {
			default_reader: None,
			supports_native_viewer: false,
			progress_model: ProgressModel::Paged,
			thumbnail: ThumbnailCapability::UploadOnly,
			supports_page_analysis: false,
			supports_readium: false,
			supports_search: false,
			supports_opds_pse: false,
			supports_kobo_sync: false,
		}
	}
}

/// Public descriptor of a media format registered in Stump.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SimpleObject)]
pub struct SupportedFormat {
	/// Stable machine identifier (e.g., `"epub"`, `"pdf"`, `"zip"`, `"rar"`).
	pub id: String,
	/// Human-friendly display label.
	pub display_name: String,
	/// Recognized lowercase filename suffixes without leading dots.
	pub extensions: Vec<String>,
	/// Canonical MIME type associated with the format.
	pub mime_type: String,
	/// Accepted MIME types inferred from file magic bytes during uploads.
	pub upload_accept_mimes: Vec<String>,
	/// Capabilities exposed by this format.
	pub capabilities: FormatCapabilities,
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_unknown_capabilities_defaults() {
		let caps = FormatCapabilities::unknown();
		assert_eq!(caps.default_reader, None);
		assert!(!caps.supports_native_viewer);
		assert_eq!(caps.progress_model, ProgressModel::Paged);
		assert_eq!(caps.thumbnail, ThumbnailCapability::UploadOnly);
		assert!(!caps.supports_page_analysis);
		assert!(!caps.supports_readium);
		assert!(!caps.supports_search);
		assert!(!caps.supports_opds_pse);
		assert!(!caps.supports_kobo_sync);
	}

	#[test]
	fn test_format_capabilities_serde_round_trip() {
		let format = SupportedFormat {
			id: "epub".to_string(),
			display_name: "EPUB".to_string(),
			extensions: vec!["epub".to_string()],
			mime_type: "application/epub+zip".to_string(),
			upload_accept_mimes: vec![
				"application/epub+zip".to_string(),
				"application/zip".to_string(),
			],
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

		let json = serde_json::to_string(&format).expect("serialize format");
		assert!(json.contains("\"REFLOWABLE\""));
		assert!(json.contains("\"LOCATOR\""));
		assert!(json.contains("\"COVER_ONLY\""));

		let decoded: SupportedFormat =
			serde_json::from_str(&json).expect("deserialize format");
		assert_eq!(decoded, format);
	}
}
