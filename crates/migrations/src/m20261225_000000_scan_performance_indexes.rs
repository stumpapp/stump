use sea_orm_migration::prelude::*;

/// Indexes for columns the scanner and the API filter or join on. Neither Postgres nor SQLite
/// index foreign keys on their own, so `media_tags` was scanned completely for every book, and
/// lookups of `media.path` read the whole media table
const INDEXES: &[(&str, &str, &str)] = &[
	("idx_media_path", "media", "path"),
	("idx_media_tags_media_id", "media_tags", "media_id"),
	("idx_media_tags_tag_id", "media_tags", "tag_id"),
	("idx_series_tags_series_id", "series_tags", "series_id"),
	("idx_series_tags_tag_id", "series_tags", "tag_id"),
	("idx_library_tags_library_id", "library_tags", "library_id"),
	(
		"idx_library_configs_library_id",
		"library_configs",
		"library_id",
	),
	("idx_favorite_media_media_id", "favorite_media", "media_id"),
	("idx_bookmarks_media_id", "bookmarks", "media_id"),
	(
		"idx_media_annotations_media_id",
		"media_annotations",
		"media_id",
	),
	("idx_reviews_media_id", "reviews", "media_id"),
	(
		"idx_journal_entries_media_id",
		"journal_entries",
		"media_id",
	),
];

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
	async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
		for (name, table, column) in INDEXES {
			manager
				.create_index(
					Index::create()
						.name(*name)
						.table(Alias::new(*table))
						.col(Alias::new(*column))
						.if_not_exists()
						.to_owned(),
				)
				.await?;
		}
		Ok(())
	}

	async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
		for (name, table, _) in INDEXES {
			manager
				.drop_index(
					Index::drop()
						.name(*name)
						.table(Alias::new(*table))
						.if_exists()
						.to_owned(),
				)
				.await?;
		}
		Ok(())
	}
}
