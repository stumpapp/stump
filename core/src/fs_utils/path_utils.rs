use std::{ffi::OsStr, path::Path};

use crate::fs_utils::ContentType;

pub trait IsImage {
	fn is_image(&self) -> bool;
}

pub trait OsStrUtils {
	fn try_to_string(&self) -> Option<String>;
}

impl OsStrUtils for OsStr {
	fn try_to_string(&self) -> Option<String> {
		self.to_str().map(ToString::to_string)
	}
}

pub struct FileParts {
	pub file_name: String,
	pub file_stem: String,
	pub extension: String,
}

pub trait PathUtils {
	/// Returns the file name, file stem, and extension of the file.
	fn file_parts(&self) -> FileParts;
	/// Returns the result of `infer::get_from_path`.
	fn infer_kind(&self) -> std::io::Result<Option<infer::Type>>;
	/// Returns the content type of the file based on the extension.
	fn naive_content_type(&self) -> ContentType;
	/// Returns true if the file is hidden (i.e. starts with a dot). Also checks for
	/// files within a __MACOSX directory.
	fn is_hidden_file(&self) -> bool;
	/// Returns true if the file is supported by Stump.
	fn is_default_ignored(&self) -> bool;
	/// Returns true if the file is a supported media file (zip/cbz, rar/cbr, epub or pdf).
	fn is_supported(&self) -> bool;
	/// Like [`PathUtils::is_supported`], but always reads the start of the file instead of
	/// trusting an archive extension. Meant for files which are not in the database yet
	fn is_supported_content(&self) -> bool;
	/// Returns true if the file is an image.
	fn is_image(&self) -> bool;
}

impl PathUtils for Path {
	fn file_parts(&self) -> FileParts {
		let file_name = self
			.file_name()
			.and_then(OsStrUtils::try_to_string)
			.unwrap_or_else(|| {
				tracing::warn!(path = ?self, "Failed to get file name");
				String::default()
			});
		let file_stem = self
			.file_stem()
			.and_then(OsStrUtils::try_to_string)
			.unwrap_or_else(|| {
				tracing::warn!(path = ?self, "Failed to get file stem");
				String::default()
			});
		let extension = self
			.extension()
			.and_then(OsStrUtils::try_to_string)
			.unwrap_or_default();

		FileParts {
			file_name,
			file_stem,
			extension,
		}
	}

	/// Returns the result of `infer::get_from_path`.
	fn infer_kind(&self) -> std::io::Result<Option<infer::Type>> {
		infer::get_from_path(self)
	}

	fn naive_content_type(&self) -> ContentType {
		let extension = self
			.extension()
			.and_then(|e| e.to_str())
			.unwrap_or_default();

		if extension.is_empty() {
			return ContentType::UNKNOWN;
		}

		ContentType::from_extension(extension)
	}

	/// Returns true if the file is hidden (i.e. starts with a dot).
	fn is_hidden_file(&self) -> bool {
		// If the file is contained inside of a __MACOSX directory, assume it is hidden.
		// We don't want to deal with these files.
		if self.starts_with("__MACOSX") {
			return true;
		}

		let file_name = self
			.file_name()
			.and_then(OsStrUtils::try_to_string)
			.unwrap_or_else(|| {
				tracing::warn!(path = ?self, "Failed to get file name");
				String::default()
			});

		file_name.starts_with('.')
	}

	// TODO(327): Remove infer usage
	/// Returns true if the file is a supported media file. A supported archive extension
	/// (zip/cbz, rar/cbr, epub, pdf) is trusted without opening the file. Any other file is
	/// checked with [`PathUtils::is_supported_content`], which reads its start with infer.
	fn is_supported(&self) -> bool {
		// Opening every file to sniff its type turns a scan of an unchanged library into one
		// random read per book, which takes hours on spinning disks with millions of books
		let by_extension = self.naive_content_type();
		if by_extension.is_zip()
			|| by_extension.is_rar()
			|| by_extension.is_epub()
			|| by_extension == ContentType::PDF
		{
			return true;
		}
		self.is_supported_content()
	}

	/// Strict check using infer when it can determine the file type, falling back to the
	/// extension when it cannot
	fn is_supported_content(&self) -> bool {
		let content_type = ContentType::from_path(self);
		content_type.is_zip()
			|| content_type.is_rar()
			|| content_type.is_epub()
			|| content_type == ContentType::PDF
	}

	/// Returns true when the scanner should not persist the file to the database.
	/// First checks if the file is hidden (i.e. starts with a dot), then checks if
	/// the file is supported by Stump.
	fn is_default_ignored(&self) -> bool {
		if self.is_hidden_file() {
			return true;
		}

		!self.is_supported()
	}

	/// Returns true if the file is an image. This is a naive check based on the extension.
	fn is_image(&self) -> bool {
		self.naive_content_type().is_image()
	}
}
