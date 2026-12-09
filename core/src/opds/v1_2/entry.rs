//! This module defines the [`OpdsEntry`] struct for representing an OPDS catalogue entry
//! as specified at https://specs.opds.io/opds-1.2#5-opds-catalog-entry-documents

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::vec;

use chrono::{self, DateTime, FixedOffset};
use models::entity::{library, series};
use models::shared::format::ThumbnailCapability;
use urlencoding::encode;
use xml::{EventWriter, writer::XmlEvent};

use crate::config::StumpConfig;
use crate::error::CoreResult;
use crate::fs_utils::{ContentType, FileParts, PathUtils};
use crate::media::format::capabilities_for_extension;
use crate::media::processor::get_content_types_for_pages;
use crate::opds::v1_2::link::OpdsStreamLink;
use crate::opds::v2_0::entity::OPDSPublicationEntity;

use super::{
	link::{OpdsLink, OpdsLinkRel, OpdsLinkType},
	util,
};

#[derive(Debug)]
/// A struct for representing an OPDS catalogue entry as specified at
/// https://specs.opds.io/opds-1.2#5-opds-catalog-entry-documents
pub struct OpdsEntry {
	id: String,
	updated: DateTime<FixedOffset>,
	title: String,
	summary: Option<String>,
	content: Option<String>,
	authors: Option<Vec<String>>,
	links: Vec<OpdsLink>,
	stream_link: Option<OpdsStreamLink>,
}

impl OpdsEntry {
	#[allow(clippy::too_many_arguments)]
	pub fn new(
		id: String,
		updated: DateTime<FixedOffset>,
		title: String,
		summary: Option<String>,
		content: Option<String>,
		authors: Option<Vec<String>>,
		links: Option<Vec<OpdsLink>>,
		stream_link: Option<OpdsStreamLink>,
	) -> Self {
		let links = links.unwrap_or_default();

		Self {
			id,
			updated,
			title,
			summary,
			content,
			authors,
			links,
			stream_link,
		}
	}

	pub fn write(&self, writer: &mut EventWriter<Vec<u8>>) -> CoreResult<()> {
		writer.write(XmlEvent::start_element("entry"))?;

		util::write_xml_element("title", self.title.as_str(), writer)?;
		util::write_xml_element("id", self.id.as_str(), writer)?;
		util::write_xml_element("updated", &self.updated.to_rfc3339(), writer)?;

		if let Some(summary) = &self.summary {
			util::write_xml_element("summary", summary.as_str(), writer)?;
		}

		if let Some(content) = self.get_content() {
			util::write_xml_content(content.as_str(), writer)?;
		} else {
			writer.write(XmlEvent::start_element("content"))?;
			writer.write(XmlEvent::end_element())?;
		}

		if let Some(authors) = &self.authors {
			writer.write(XmlEvent::start_element("author"))?;

			for author in authors {
				util::write_xml_element("name", author.as_str(), writer)?;
			}

			writer.write(XmlEvent::end_element())?; // end of author
		}

		for link in &self.links {
			link.write(writer)?;
		}

		if let Some(stream_link) = &self.stream_link {
			stream_link.write(writer)?;
		}

		writer.write(XmlEvent::end_element())?; // end of entry

		Ok(())
	}

	fn get_content(&self) -> Option<String> {
		self.content
			.as_ref()
			.map(|content| content.clone().replace('\n', "<br/>"))
	}
}

#[async_trait::async_trait]
pub trait IntoOPDSEntry {
	async fn into_opds_entry(self) -> OpdsEntry;
}

pub struct OPDSEntryBuilder<T> {
	data: T,
	api_key: Option<String>,
	base_path: String,
}

impl<T> OPDSEntryBuilder<T> {
	pub fn new(data: T, api_key: Option<String>) -> Self {
		Self {
			data,
			api_key,
			base_path: String::new(),
		}
	}

	pub fn with_base_path(mut self, base_path: &str) -> Self {
		self.base_path = base_path.to_string();
		self
	}

	fn format_url(&self, path: &str) -> String {
		if let Some(ref api_key) = self.api_key {
			format!("{}/opds/{}/v1.2/{}", self.base_path, api_key, path)
		} else {
			format!("{}/opds/v1.2/{}", self.base_path, path)
		}
	}
}

#[async_trait::async_trait]
impl IntoOPDSEntry for OPDSEntryBuilder<library::Model> {
	async fn into_opds_entry(self) -> OpdsEntry {
		let mut links = Vec::new();

		let nav_link = OpdsLink::new(
			OpdsLinkType::Navigation,
			OpdsLinkRel::Subsection,
			self.format_url(&format!("libraries/{}", self.data.id)),
		);

		links.push(nav_link);

		OpdsEntry {
			id: self.data.id,
			updated: self.data.updated_at.unwrap_or_default(),
			title: self.data.name,
			summary: None,
			content: self.data.description,
			authors: None,
			links,
			stream_link: None,
		}
	}
}

#[async_trait::async_trait]
impl IntoOPDSEntry for OPDSEntryBuilder<series::Model> {
	async fn into_opds_entry(self) -> OpdsEntry {
		let mut links = Vec::new();

		let nav_link = OpdsLink::new(
			OpdsLinkType::Navigation,
			OpdsLinkRel::Subsection,
			self.format_url(&format!("series/{}", self.data.id)),
		);

		links.push(nav_link);

		OpdsEntry {
			id: self.data.id.to_string(),
			updated: self.data.updated_at.unwrap_or_default(),
			title: self.data.name,
			summary: None,
			content: self.data.description,
			authors: None,
			links,
			stream_link: None,
		}
	}
}

#[async_trait::async_trait]
impl IntoOPDSEntry for OPDSEntryBuilder<OPDSPublicationEntity> {
	async fn into_opds_entry(self) -> OpdsEntry {
		let base_url = self.format_url(&format!("books/{}", self.data.media.id));

		let path_buf = PathBuf::from(self.data.media.path.as_str());
		let FileParts { file_name, .. } = path_buf.file_parts();
		let file_name_encoded = encode(&file_name);

		let caps = capabilities_for_extension(&self.data.media.extension);
		let entry_file_acquisition_link_type = OpdsLinkType::from_extension(
			&self.data.media.extension,
		)
		.unwrap_or_else(|| {
			tracing::error!(
				?self.data.media.extension,
				"Failed to convert file extension to OPDS link type"
			);
			OpdsLinkType::OctetStream
		});

		let (links, stream_link) = if caps.supports_opds_pse {
			let (current_page, last_read_at) =
				self.data.reading_session.map_or((None, None), |session| {
					(session.end_page, session.updated_at)
				});

			let target_pages = if let Some(page) = current_page {
				vec![1, page]
			} else {
				vec![1]
			};

			let page_content_types = get_content_types_for_pages(
				&self.data.media.path,
				target_pages,
				// this debug() should be fine, config is required only for general processor
				// interfaces but shouldn't be needed for this one
				&StumpConfig::debug(),
			)
			.await
			.unwrap_or_else(|error| {
				tracing::error!(error = ?error, "Failed to get content types for pages");
				HashMap::default()
			});
			tracing::trace!(?page_content_types, "Got page content types");

			let thumbnail_link_type = page_content_types
				.get(&1)
				.unwrap_or_else(|| {
					tracing::error!("Failed to get content type for thumbnail");
					&ContentType::JPEG
				})
				.to_owned();

			let current_page_link_type = match current_page {
				Some(page) if page < self.data.media.pages => page_content_types
					.get(&page)
					.unwrap_or_else(|| {
						tracing::error!("Failed to get content type for current page");
						&ContentType::JPEG
					})
					.to_owned(),
				Some(page) => {
					tracing::warn!(
						current_page = ?page,
						book_pages = ?self.data.media.pages,
						"Current page is out of bounds!"
					);
					thumbnail_link_type
				},
				_ => thumbnail_link_type,
			};

			let thumbnail_opds_link_type = OpdsLinkType::try_from(thumbnail_link_type)
				.unwrap_or_else(|error| {
					tracing::error!(
						error = ?error,
						?thumbnail_link_type,
						"Failed to convert thumbnail content type to OPDS link type"
					);
					OpdsLinkType::ImageJpeg
				});

			let links = vec![
				OpdsLink::new(
					thumbnail_opds_link_type,
					OpdsLinkRel::Thumbnail,
					format!("{base_url}/thumbnail"),
				),
				OpdsLink::new(
					thumbnail_opds_link_type,
					OpdsLinkRel::Image,
					format!("{base_url}/pages/0?zero_based=true"),
				),
				OpdsLink::new(
					entry_file_acquisition_link_type,
					OpdsLinkRel::Acquisition,
					format!("{base_url}/file/{file_name_encoded}"),
				),
			];

			let stream_link = OpdsStreamLink::new(
				self.data.media.id.clone(),
				self.data.media.pages.to_string(),
				current_page_link_type.to_string(),
				current_page.map(|page| page.to_string()),
				last_read_at.map(|date| date.to_string()),
				self.api_key.clone(),
			)
			.with_base_path(&self.base_path);

			(links, Some(stream_link))
		} else {
			let mut links = Vec::with_capacity(2);
			let thumb_content_type =
				if let Some(ref thumb_path) = self.data.media.thumbnail_path {
					Some(ContentType::from_path(Path::new(thumb_path)))
				} else if caps.thumbnail != ThumbnailCapability::UploadOnly {
					get_content_types_for_pages(
						&self.data.media.path,
						vec![1],
						&StumpConfig::debug(),
					)
					.await
					.ok()
					.and_then(|map| map.get(&1).copied())
					.or(Some(ContentType::JPEG))
				} else {
					None
				};

			if let Some(ct) = thumb_content_type {
				let opds_type =
					OpdsLinkType::try_from(ct).unwrap_or(OpdsLinkType::ImageJpeg);
				links.push(OpdsLink::new(
					opds_type,
					OpdsLinkRel::Thumbnail,
					format!("{base_url}/thumbnail"),
				));
			}

			links.push(OpdsLink::new(
				entry_file_acquisition_link_type,
				OpdsLinkRel::Acquisition,
				format!("{base_url}/file/{file_name_encoded}"),
			));

			(links, None)
		};

		let mib = self.data.media.size as f64 / (1024.0 * 1024.0);

		let title = self
			.data
			.metadata
			.as_ref()
			.and_then(|m| m.title.clone())
			.unwrap_or_else(|| self.data.media.name.clone());
		let summary = self.data.metadata.as_ref().and_then(|m| m.summary.clone());
		let authors = self
			.data
			.metadata
			.as_ref()
			.and_then(|m| m.writers.clone())
			.map(|w| {
				w.split(',')
					.map(|s| s.trim().to_string())
					.collect::<Vec<_>>()
			})
			.filter(|v| !v.is_empty());

		let content = match &summary {
			Some(s) => Some(format!(
				"{:.1} MiB - {}<br/><br/>{}",
				mib, self.data.media.extension, s
			)),
			None => Some(format!("{:.1} MiB - {}", mib, self.data.media.extension)),
		};

		OpdsEntry {
			id: self.data.media.id.to_string(),
			title,
			updated: chrono::Utc::now().into(),
			summary,
			content,
			links,
			authors,
			stream_link,
		}
	}
}

#[cfg(test)]
mod tests {

	#[tokio::test]
	async fn builder_supports_subpaths_with_api_keys() {
		let entry = OPDSEntryBuilder::new(library(), Some("key".to_string()))
			.with_base_path("/mysubpath/mysvc")
			.into_opds_entry()
			.await;
		assert_eq!(
			entry.links[0].href,
			"/mysubpath/mysvc/opds/key/v1.2/libraries/123"
		);
	}

	#[tokio::test]
	async fn builder_supports_subpaths_for_page_streaming() {
		let entry = OPDSEntryBuilder::new(book(), Some("key".to_string()))
			.with_base_path("/mysubpath/mysvc")
			.into_opds_entry()
			.await;

		let mut writer = EventWriter::new(Vec::new());
		entry.write(&mut writer).unwrap();
		let result = String::from_utf8(writer.into_inner()).unwrap();

		assert!(result.contains(
			"href=\"/mysubpath/mysvc/opds/key/v1.2/books/456/pages/{pageNumber}?zero_based=true\""
		));
	}
	use std::str::FromStr;

	use models::entity::media;
	use models::shared::enums::FileStatus;

	use super::*;
	use crate::opds::v1_2::tests::normalize_xml;

	#[test]
	fn test_opds_entry() {
		let links = vec![
			OpdsLink::new(
				OpdsLinkType::ImagePng,
				OpdsLinkRel::Image,
				"/covers/4561.lrg.png".to_string(),
			),
			OpdsLink::new(
				OpdsLinkType::ImageGif,
				OpdsLinkRel::Thumbnail,
				"/covers/4561.thmb.gif".to_string(),
			),
		];

		let stream_link = OpdsStreamLink::new(
			"123".to_string(),
			"35".to_string(),
			"image/jpeg".to_string(),
			Some("10".to_string()),
			Some("2010-01-10T10:01:11Z".to_string()),
			None,
		);

		let updated = DateTime::from_str("2010-01-10T10:01:11Z").unwrap();
		let entry = OpdsEntry::new(
			"urn:uuid:6409a00b-7bf2-405e-826c-3fdff0fd0734".to_string(),
			updated,
			"Modern Online Philately".to_string(),
			Some("A summary of the book.".to_string()),
			Some("The definitive reference for the web-curious philatelist.".to_string()),
			Some(vec!["Harold McGee".to_string()]),
			Some(links),
			Some(stream_link),
		);

		let mut writer = EventWriter::new(Vec::new());
		entry.write(&mut writer).unwrap();

		let result = String::from_utf8(writer.into_inner()).unwrap();
		let expected_result = normalize_xml(
			r#"
			<?xml version="1.0" encoding="UTF-8"?>
			<entry>
				<title>Modern Online Philately</title>
				<id>urn:uuid:6409a00b-7bf2-405e-826c-3fdff0fd0734</id>
				<updated>2010-01-10T10:01:11+00:00</updated>
				<summary>A summary of the book.</summary>
				<content type="html">The definitive reference for the web-curious philatelist.</content>
				<author>
					<name>Harold McGee</name>
				</author>
				<link type="image/png"
							rel="http://opds-spec.org/image"
							href="/covers/4561.lrg.png" />
				<link type="image/gif"
							rel="http://opds-spec.org/image/thumbnail"
							href="/covers/4561.thmb.gif" />
				<link href="/opds/v1.2/books/123/pages/{pageNumber}?zero_based=true"
							type="image/jpeg"
							rel="http://vaemendis.net/opds-pse/stream"
							pse:count="35"
							pse:lastRead="10"
							pse:lastReadDate="2010-01-10T10:01:11Z"
				/>
			</entry>
			"#,
		);

		assert_eq!(result, expected_result);
	}

	fn library() -> library::Model {
		library::Model {
			id: "123".to_string(),
			name: "A library".to_string(),
			created_at: chrono::Utc::now().into(),
			updated_at: Some(chrono::Utc::now().into()),
			description: None,
			emoji: None,
			last_scanned_at: None,
			config_id: 1,
			path: String::default(),
			status: FileStatus::Ready,
			thumbnail_meta: None,
			thumbnail_path: None,
		}
	}

	fn book() -> OPDSPublicationEntity {
		OPDSPublicationEntity {
			media: media::Model {
				id: "456".to_string(),
				name: "A book".to_string(),
				created_at: chrono::Utc::now().into(),
				updated_at: Some(chrono::Utc::now().into()),
				deleted_at: None,
				extension: "cbz".to_string(),
				path: "book.cbz".to_string(),
				status: FileStatus::Ready,
				hash: None,
				koreader_hash: None,
				series_id: None,
				library_id: "123".to_string(),
				pages: 10,
				modified_at: None,
				size: 2000,
				thumbnail_meta: None,
				thumbnail_path: None,
				is_oneshot: false,
			},
			metadata: None,
			series: None,
			reading_session: None,
		}
	}

	#[tokio::test]
	async fn test_builder_url_format_with_api_key() {
		let builder = OPDSEntryBuilder::new(library(), Some("api_key".to_string()));
		let entry = builder.into_opds_entry().await;
		assert_eq!(entry.links[0].href, "/opds/api_key/v1.2/libraries/123");
	}

	#[tokio::test]
	async fn test_builder_url_format_without_api_key() {
		let builder = OPDSEntryBuilder::new(library(), None);
		let entry = builder.into_opds_entry().await;
		assert_eq!(entry.links[0].href, "/opds/v1.2/libraries/123");
	}
}
