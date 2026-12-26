//! Capability-segregated media format registry and format handlers.
//!
//! Instead of forcing every file format through a single monolithic processor trait,
//! Stump separates universal ingestion concerns ([`MediaFormatHandler`]) from optional
//! capabilities:
//!
//! - [`PagedMediaReader`]: discrete indexed visual page formats (`CBZ`, `CBR`, `PDF`).
//! - [`PublicationSource`] & [`OpenPublication`]: reflowable Readium publications (`EPUB`, etc.).
//! - [`FormatRegistry`](registry): static ordered registry driving detection, upload
//!   validation, scanner routing, thumbnail extraction, analysis gating, OPDS, Readium,
//!   and GraphQL capability metadata.

mod epub;
mod pdf;
mod rar;
pub mod registry;
pub mod traits;
mod zip;

#[cfg(test)]
mod tests;

pub use epub::{EpubFormat, EpubPublication};
pub use pdf::PdfFormat;
pub use rar::RarFormat;
pub use registry::{
	all_handlers, by_extension, by_file_name, capabilities_for_extension,
	capabilities_for_path, capabilities_for_path_async, detect_path, detect_path_async,
	is_supported_path, kobo_extensions, load_publication_outline, open_publication,
	readium_extensions, supported_formats, validate_book_upload,
	validate_series_upload_entry,
};
pub use traits::{
	AsyncPageFuture, FormatDescriptor, MediaFormatHandler, OpenPublication,
	PagedMediaReader, PublicationMetadata, PublicationOutline, PublicationResource,
	PublicationResourceData, PublicationRootInfo, PublicationSource,
	PublicationSpineItem, PublicationTocEntry, ReadSeek, SpineSearchText,
};
pub use zip::ZipFormat;
