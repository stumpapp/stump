use crate::data::{AuthContext, CoreContext};
use async_graphql::{ComplexObject, Context, Result, SimpleObject};
use models::entity::{bookmark, media, media_annotation};
use sea_orm::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
	collections::HashMap,
	path::{Path, PathBuf},
};
use stump_core::media::format::{
	PublicationOutline, PublicationTocEntry, load_publication_outline,
};
use tokio::task::spawn_blocking;

use super::bookmark::Bookmark;
use super::media::Media;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpubContent {
	label: String,
	content: PathBuf,
	children: Vec<EpubContent>,
	play_order: u32,
}

impl From<PublicationTocEntry> for EpubContent {
	fn from(entry: PublicationTocEntry) -> EpubContent {
		EpubContent {
			label: entry.label,
			content: PathBuf::from(entry.href),
			children: entry.children.into_iter().map(EpubContent::from).collect(),
			play_order: entry.play_order,
		}
	}
}

#[derive(Debug, Clone, SimpleObject)]
pub struct SpineItem {
	pub idref: String,
	pub id: Option<String>,
	pub properties: Option<String>,
	pub linear: bool,
}

#[derive(Debug, Clone, SimpleObject)]
#[graphql(complex)]
pub struct Epub {
	pub media_id: String,
	pub spine: Vec<SpineItem>,
	pub resources: HashMap<String, (String, String)>,
	// Note: Not using [EpubContent] since it is recursive and selections would be a nightmare
	pub toc: Vec<String>,
	pub metadata: HashMap<String, Vec<String>>,
	pub root_base: String,
	pub root_file: String,
	pub extra_css: Vec<String>,
}

impl Epub {
	/// Build a GraphQL `Epub` object from a format-agnostic [`PublicationOutline`].
	pub fn from_outline(media_id: String, outline: PublicationOutline) -> Result<Self> {
		let resources = outline
			.resources
			.into_iter()
			.map(|res| (res.id, (res.package_path, res.media_type)))
			.collect::<HashMap<String, (String, String)>>();

		let toc = outline
			.toc
			.into_iter()
			.map(|entry| Ok(serde_json::to_string(&EpubContent::from(entry))?))
			.collect::<Result<Vec<String>>>()?;

		let spine = outline
			.spine
			.into_iter()
			.map(|item| SpineItem {
				idref: item.idref,
				id: item.id,
				properties: item.properties,
				linear: item.linear,
			})
			.collect();

		Ok(Self {
			media_id,
			spine,
			resources,
			toc,
			metadata: outline.root_info.raw_metadata,
			root_base: outline.root_info.root_base,
			root_file: outline.root_info.root_file,
			extra_css: outline.root_info.extra_css,
		})
	}

	/// Offload loading a publication outline for `ident` onto the blocking pool.
	pub async fn load_for_media(ident: media::MediaIdentSelect) -> Result<Self> {
		let path = ident.path;
		let outline = spawn_blocking(move || load_publication_outline(Path::new(&path)))
			.await
			.map_err(|e| {
				tracing::error!(error = ?e, "Failed to join publication outline task");
				"Error parsing publication"
			})?
			.map_err(|e| {
				tracing::error!(error = ?e, "Error parsing publication");
				"Error parsing publication"
			})?;

		Self::from_outline(ident.id, outline)
	}
}

#[ComplexObject]
impl Epub {
	async fn annotations(
		&self,
		ctx: &Context<'_>,
	) -> Result<Vec<media_annotation::Model>> {
		let user_id = ctx.data::<AuthContext>()?.id();
		let media_id = self.media_id.clone();
		let conn = ctx.data::<CoreContext>()?.conn.as_ref();

		let sessions = media_annotation::Entity::find()
			.filter(media_annotation::Column::UserId.eq(user_id))
			.filter(media_annotation::Column::MediaId.eq(media_id))
			.all(conn)
			.await?;

		Ok(sessions)
	}

	async fn bookmarks(&self, ctx: &Context<'_>) -> Result<Vec<Bookmark>> {
		let AuthContext { user, .. } = ctx.data::<AuthContext>()?;
		let conn = ctx.data::<CoreContext>()?.conn.as_ref();
		if self.media_id.is_empty() {
			return Err("Media ID not set".into());
		}

		let id = self.media_id.clone();

		Ok(
			bookmark::Entity::find_for_user_and_media_id(user, id.as_ref())
				.into_model::<bookmark::Model>()
				.all(conn)
				.await?
				.into_iter()
				.map(Bookmark::from)
				.collect(),
		)
	}

	async fn media(&self, ctx: &Context<'_>) -> Result<Media> {
		let conn = ctx.data::<CoreContext>()?.conn.as_ref();

		let model = media::ModelWithMetadata::find_by_id(self.media_id.clone())
			.into_model::<media::ModelWithMetadata>()
			.one(conn)
			.await?
			.ok_or("Media not found")?;

		Ok(model.into())
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use models::entity::media::MediaIdentSelect;
	use stump_core::media::format::{
		PublicationResource, PublicationRootInfo, PublicationSpineItem,
	};

	#[test]
	fn test_epub_from_outline() {
		let outline = PublicationOutline {
			spine: vec![PublicationSpineItem {
				spine_index: 0,
				idref: "chap1".to_string(),
				id: Some("item1".to_string()),
				package_path: Some("test.html".to_string()),
				media_type: "application/xhtml+xml".to_string(),
				title: Some("test".to_string()),
				linear: true,
				properties: None,
				position_weight: Some(128),
				search_weight: None,
			}],
			resources: vec![PublicationResource {
				id: "test.css".to_string(),
				package_path: "test.css".to_string(),
				media_type: "text/css".to_string(),
				properties: None,
				is_spine_item: false,
			}],
			toc: vec![PublicationTocEntry {
				label: "test".to_string(),
				href: "test.html".to_string(),
				media_type: Some("application/xhtml+xml".to_string()),
				play_order: 0,
				children: vec![],
			}],
			root_info: PublicationRootInfo {
				root_base: "/".to_string(),
				root_file: "test.html".to_string(),
				extra_css: vec!["extra.css".to_string()],
				raw_metadata: HashMap::from([(
					"title".to_string(),
					vec!["Test Book".to_string()],
				)]),
			},
		};

		let epub = Epub::from_outline("test".to_string(), outline).unwrap();
		assert_eq!(epub.media_id, "test");
		assert_eq!(epub.spine.len(), 1);
		assert_eq!(epub.spine[0].idref, "chap1");
		assert_eq!(epub.resources.get("test.css").unwrap().0, "test.css");
		assert_eq!(epub.resources.get("test.css").unwrap().1, "text/css");
		assert_eq!(epub.toc.len(), 1);
		assert_eq!(
			epub.toc[0],
			"{\"label\":\"test\",\"content\":\"test.html\",\"children\":[],\"play_order\":0}"
		);
		assert_eq!(epub.root_base, "/");
		assert_eq!(epub.root_file, "test.html");
		assert_eq!(epub.extra_css, vec!["extra.css"]);
		assert_eq!(
			epub.metadata.get("title").unwrap(),
			&vec!["Test Book".to_string()]
		);
	}

	#[tokio::test]
	async fn test_epub_load_for_media_rejects_missing_file() {
		let result = Epub::load_for_media(MediaIdentSelect {
			id: "missing".to_string(),
			path: "/nonexistent/path/to/book.epub".to_string(),
		})
		.await;
		assert!(result.is_err());
	}
}
