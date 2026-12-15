use zip::result::ZipError;

use crate::media::processor::error::MediaProcessorError;

#[derive(Debug, thiserror::Error)]
pub enum ReadiumError {
	#[error("Failed to open epub: {0}")]
	EpubOpen(String),
	#[error("Failed to read epub: {0}")]
	EpubRead(String),
	#[error("Failed to build RWPM structure: {0}")]
	Builder(String),
	#[error("Resource not found: {0}")]
	ResourceNotFound(String),
	#[error("Format does not support Readium publications: {0}")]
	UnsupportedFormat(String),
	#[error("An IO error occurred: {0}")]
	Io(#[from] std::io::Error),
	#[error("A zip error occurred: {0}")]
	Zip(#[from] ZipError),
}

impl From<MediaProcessorError> for ReadiumError {
	fn from(err: MediaProcessorError) -> Self {
		match err {
			MediaProcessorError::FileNotFound => Self::Io(std::io::Error::new(
				std::io::ErrorKind::NotFound,
				"Media file was not found",
			)),
			MediaProcessorError::Io(io_err) => Self::Io(io_err),
			MediaProcessorError::UnsupportedFile(msg) => Self::UnsupportedFormat(msg),
			other => Self::EpubRead(other.to_string()),
		}
	}
}
