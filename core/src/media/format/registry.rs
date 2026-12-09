use std::{io::Read, path::Path};

use models::shared::format::{FormatCapabilities, SupportedFormat};

use crate::{
	fs_utils::ContentType,
	media::{
		format::{
			EpubFormat, MediaFormatHandler, OpenPublication, PdfFormat,
			PublicationOutline, RarFormat, ReadSeek, ZipFormat,
			traits::{matches_extension_list, validate_magic_bytes},
		},
		processor::error::MediaProcessorError,
	},
};

const MAX_SIDECAR_JSON_BYTES: usize = 2 * 1024 * 1024;

/// Ordered list of registered media format handlers.
///
/// Specific container subtypes MUST appear before generic containers (e.g.,
/// `EpubFormat` before `ZipFormat`) so `.epub` files whose container magic sniffs
/// as `application/zip` resolve unambiguously.
static HANDLERS: &[&dyn MediaFormatHandler] =
	&[&EpubFormat, &PdfFormat, &RarFormat, &ZipFormat];

/// Sidecar companion formats permitted alongside books in series `.zip` uploads.
const SERIES_SIDECAR_TYPES: &[(&str, &[&str])] = &[
	("xml", &["application/xml", "text/xml"]),
	("json", &["application/json"]),
	("png", &["image/png"]),
	("jpg", &["image/jpeg"]),
	("jpeg", &["image/jpeg"]),
	("webp", &["image/webp"]),
	("gif", &["image/gif"]),
	("heif", &["image/heif"]),
	("jxl", &["image/jxl"]),
	("avif", &["image/avif"]),
];

/// Return all registered media format handlers.
pub fn all_handlers() -> &'static [&'static dyn MediaFormatHandler] {
	HANDLERS
}

/// Return serializable metadata + capabilities for every registered media format.
pub fn supported_formats() -> Vec<SupportedFormat> {
	HANDLERS
		.iter()
		.map(|handler| handler.descriptor().to_supported_format())
		.collect()
}

/// Look up a registered format handler by exact filename extension (without leading dot).
pub fn by_extension(extension: &str) -> Option<&'static dyn MediaFormatHandler> {
	let normalized = extension
		.trim()
		.trim_start_matches('.')
		.to_ascii_lowercase();
	if normalized.is_empty() {
		return None;
	}
	HANDLERS.iter().copied().find(|handler| {
		handler
			.descriptor()
			.extensions
			.iter()
			.any(|ext| *ext == normalized)
	})
}

/// Look up a registered format handler by filename.
pub fn by_file_name(file_name: &str) -> Option<&'static dyn MediaFormatHandler> {
	HANDLERS
		.iter()
		.copied()
		.find(|handler| handler.descriptor().matches_file_name(file_name))
}

/// Look up a registered format handler by upload-allowed filename extension.
pub fn by_upload_file_name(file_name: &str) -> Option<&'static dyn MediaFormatHandler> {
	HANDLERS
		.iter()
		.copied()
		.find(|handler| handler.descriptor().matches_upload_file_name(file_name))
}

fn sniff_content_type_sync(path: &Path) -> Option<ContentType> {
	let mime = infer::get_from_path(path)
		.ok()
		.flatten()?
		.mime_type()
		.to_string();
	Some(mime.parse::<ContentType>().unwrap_or_default())
}

async fn sniff_content_type_async(path: &Path) -> Option<ContentType> {
	let path = path.to_path_buf();
	tokio::task::spawn_blocking(move || sniff_content_type_sync(&path))
		.await
		.ok()
		.flatten()
}

fn is_extensionless_file_name(file_name: &str) -> bool {
	if file_name.ends_with(['/', '\\']) {
		return false;
	}
	let base_name = file_name.rsplit(['/', '\\']).next().unwrap_or(file_name);
	!base_name.is_empty()
		&& !base_name.starts_with('.')
		&& Path::new(base_name).extension().is_none()
}

fn should_sniff_path(file_name: &str) -> bool {
	by_file_name(file_name).is_some() || is_extensionless_file_name(file_name)
}

fn detect_by_name_and_sniff(
	file_name: &str,
	sniffed: Option<ContentType>,
) -> Option<&'static dyn MediaFormatHandler> {
	// Pass 1: Specific match requiring filename suffix alignment plus compatible sniffed MIME.
	if let Some(handler) = HANDLERS
		.iter()
		.copied()
		.find(|handler| handler.matches_file(file_name, sniffed))
	{
		return Some(handler);
	}

	// Pass 2: Misnamed archive/book recovery (e.g., a RAR file renamed `.cbz`) when
	// the filename either has an existing book extension or is a non-dotfile without an extension.
	let has_known_book_ext = by_file_name(file_name).is_some();
	let has_no_ext = is_extensionless_file_name(file_name);
	if let Some(ct) = sniffed.filter(|ct| *ct != ContentType::UNKNOWN) {
		if has_known_book_ext || has_no_ext {
			if let Some(exact) = HANDLERS
				.iter()
				.copied()
				.find(|handler| handler.descriptor().content_type == ct)
			{
				return Some(exact);
			}

			if let Some(fallback) = HANDLERS
				.iter()
				.copied()
				.find(|handler| handler.descriptor().matches_fallback_content_type(ct))
			{
				return Some(fallback);
			}

			return HANDLERS
				.iter()
				.copied()
				.find(|handler| handler.descriptor().matches_sniffed(ct));
		}
	}

	None
}

/// Detect the format handler for a filesystem path synchronously.
pub fn detect_path(path: &Path) -> Option<&'static dyn MediaFormatHandler> {
	let file_name = path.file_name()?.to_string_lossy();
	if !should_sniff_path(&file_name) {
		return None;
	}
	let sniffed = sniff_content_type_sync(path);
	detect_by_name_and_sniff(&file_name, sniffed)
}

/// Detect the format handler for a filesystem path asynchronously (offloads sniffing).
pub async fn detect_path_async(path: &Path) -> Option<&'static dyn MediaFormatHandler> {
	let file_name = path.file_name()?.to_string_lossy();
	if !should_sniff_path(&file_name) {
		return None;
	}
	let sniffed = sniff_content_type_async(path).await;
	detect_by_name_and_sniff(&file_name, sniffed)
}

/// Returns `true` when `path` resolves to a supported media format handler.
pub fn is_supported_path(path: &Path) -> bool {
	detect_path(path).is_some()
}

/// Resolve declared capabilities for a file extension, falling back to [`FormatCapabilities::unknown()`].
pub fn capabilities_for_extension(extension: &str) -> FormatCapabilities {
	by_extension(extension)
		.map(|handler| handler.descriptor().capabilities)
		.unwrap_or_else(FormatCapabilities::unknown)
}

/// Resolve declared capabilities for a media path, falling back to [`FormatCapabilities::unknown()`].
pub fn capabilities_for_path(path: &Path) -> FormatCapabilities {
	detect_path(path)
		.map(|handler| handler.descriptor().capabilities)
		.unwrap_or_else(FormatCapabilities::unknown)
}

/// Resolve declared capabilities for a media path asynchronously, offloading magic-byte sniffing.
pub async fn capabilities_for_path_async(path: &Path) -> FormatCapabilities {
	detect_path_async(path)
		.await
		.map(|handler| handler.descriptor().capabilities)
		.unwrap_or_else(FormatCapabilities::unknown)
}

/// Extensions of all formats supporting Readium manifests and web reading.
pub fn readium_extensions() -> Vec<&'static str> {
	HANDLERS
		.iter()
		.filter(|handler| handler.descriptor().capabilities.supports_readium)
		.flat_map(|handler| handler.descriptor().extensions.iter().copied())
		.collect()
}

/// Extensions of all formats participating in Kobo library synchronization.
pub fn kobo_extensions() -> Vec<&'static str> {
	HANDLERS
		.iter()
		.filter(|handler| handler.descriptor().capabilities.supports_kobo_sync)
		.flat_map(|handler| handler.descriptor().extensions.iter().copied())
		.collect()
}

/// Open a Readium publication for any Readium-capable format registered in Stump.
pub fn open_publication(
	path: &Path,
) -> Result<Box<dyn OpenPublication>, crate::readium::ReadiumError> {
	let handler = detect_path(path).ok_or_else(|| {
		crate::readium::ReadiumError::UnsupportedFormat(path.display().to_string())
	})?;
	let source = handler.as_publication().ok_or_else(|| {
		crate::readium::ReadiumError::UnsupportedFormat(
			handler.descriptor().display_name.to_string(),
		)
	})?;
	source.open(path)
}

/// Load a [`PublicationOutline`] (spine, resources, TOC, root metadata) for GraphQL consumers.
pub fn load_publication_outline(
	path: &Path,
) -> Result<PublicationOutline, crate::readium::ReadiumError> {
	let mut publication = open_publication(path)?;
	PublicationOutline::from_open(publication.as_mut())
}

/// Validate a standalone uploaded book against registered format handlers.
pub fn validate_book_upload(
	file_name: &str,
	reader: &mut dyn ReadSeek,
) -> Result<(), MediaProcessorError> {
	let handler = by_upload_file_name(file_name).ok_or_else(|| {
		MediaProcessorError::UnsupportedFile(format!(
			"File {file_name} has a disallowed extension"
		))
	})?;
	handler.validate_upload(file_name, reader)
}

/// Validate an entry inside an uploaded series `.zip` archive (registered book or sidecar asset).
pub fn validate_series_upload_entry(
	file_name: &str,
	reader: &mut dyn Read,
) -> Result<(), MediaProcessorError> {
	if let Some(handler) = by_upload_file_name(file_name) {
		return handler.validate_upload_stream(file_name, reader);
	}

	let Some((matched_ext, accepted_mimes)) =
		SERIES_SIDECAR_TYPES.iter().find_map(|(ext, mimes)| {
			matches_extension_list(file_name, &[*ext]).then_some((*ext, *mimes))
		})
	else {
		return Err(MediaProcessorError::UnsupportedFile(format!(
			"Zip contents {file_name} has a disallowed extension"
		)));
	};

	if matched_ext == "json" {
		let mut buf = Vec::new();
		reader
			.take((MAX_SIDECAR_JSON_BYTES + 1) as u64)
			.read_to_end(&mut buf)?;
		if buf.len() > MAX_SIDECAR_JSON_BYTES {
			return Err(MediaProcessorError::UnsupportedFile(format!(
				"Zip contents {file_name} exceeds maximum JSON sidecar size"
			)));
		}
		let body = buf.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&buf);
		serde_json::from_slice::<serde::de::IgnoredAny>(body).map_err(|_| {
			MediaProcessorError::UnsupportedFile(format!(
				"Zip contents {file_name} is not valid JSON"
			))
		})?;
		return Ok(());
	}

	let mut sample = Vec::with_capacity(128);
	reader.take(128).read_to_end(&mut sample)?;
	validate_magic_bytes(file_name, &sample, accepted_mimes)
}
