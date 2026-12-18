use sea_orm_migration::async_trait::async_trait;
pub use sea_orm_migration::*;

mod m20250807_202824_init;
mod m20251013_233701_add_media_metadata_fields;
mod m20251020_145410_add_thumbnail_ratio;
mod m20251112_000000_add_oidc_to_users;
mod m20251116_000000_book_club_enhancements;
mod m20251117_220701_thumbnail_placeholders;
mod m20251118_183043_media_analysis;
mod m20251220_000000_library_view_mode;
mod m20251229_185620_fancy_animations_pref;
mod m20251229_200000_thumbnail_placeholder_style_pref;
mod m20260108_000000_add_series_metadata_fields;
mod m20260116_000000_rewrite_media_annotations;
mod m20260118_204601_add_bookmark_created_at;
mod m20260128_000000_add_library_type;
mod m20260207_000000_metadata_provider_integration;
mod m20260220_000000_user_avatar_path;
mod m20260307_000000_library_skip_book_overview;
mod m20260311_000000_scheduled_jobs_redesign;
mod m20260404_185829_add_name_indexes;
mod m20260406_000000_add_kobo_sync_sessions;
mod m20260505_231341_jwt_secrets;
mod m20260519_192218_reading_sessions_v2;
mod m20260523_220757_rename_registered_reading_devices;
mod m20260525_165704_roundness_preference;
mod m20260601_000000_add_scanned_directory;
mod m20260603_164540_thumbnail_roundness_preference;
mod m20260613_000000_add_series_path_index;
mod m20260617_200820_rm_thumbnails_in_headers_pref;
mod m20260702_000000_metadata_fetch_partial_results;
mod m20260804_000000_smart_list_role_to_integer;
mod m20260811_182550_library_access;
mod m20260813_151835_library_oidc_groups;
mod m20260813_220807_user_oidc_groups;
mod m20260815_205755_avatar_image_metadata;
mod m20260816_000000_drop_legacy_epubcfi;
mod m20260830_015110_oneshots;
mod m20260921_153128_remove_server_owner;
mod m20260928_173434_bookmark_and_annotation_fks_to_session;
mod m20260930_000000_media_library;
mod m20260930_000001_virtual_series;
mod m20260930_000002_organization_mode;
mod m20261006_152724_journal_entries;
mod m20261006_225247_reading_devices;
mod m20261025_235745_drop_navigation_user_prefs;
mod m20261208_192120_roles_to_integers;

/// Forces every migration to run inside a transaction, which is not needed for
/// postgres (since it already does) and is primarily for sqlite. This is a
/// temporary patch to resolve https://github.com/stumpapp/stump/issues/1544
///
/// TODO(sea-orm): remove once `feat-sqlite-transactional-migrations` is released
struct Transactional(Box<dyn MigrationTrait>);

impl MigrationName for Transactional {
	fn name(&self) -> &str {
		self.0.name()
	}
}

#[async_trait]
impl MigrationTrait for Transactional {
	async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
		self.0.up(manager).await
	}

	async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
		self.0.down(manager).await
	}

	fn use_transaction(&self) -> Option<bool> {
		Some(true)
	}
	// ^ this is the force in method
}

pub struct Migrator;

#[async_trait]
impl MigratorTrait for Migrator {
	fn migrations() -> Vec<Box<dyn MigrationTrait>> {
		let migrations: Vec<Box<dyn MigrationTrait>> = vec![
			Box::new(m20250807_202824_init::Migration),
			Box::new(m20251013_233701_add_media_metadata_fields::Migration),
			Box::new(m20251020_145410_add_thumbnail_ratio::Migration),
			Box::new(m20251112_000000_add_oidc_to_users::Migration),
			Box::new(m20251116_000000_book_club_enhancements::Migration),
			Box::new(m20251117_220701_thumbnail_placeholders::Migration),
			Box::new(m20251118_183043_media_analysis::Migration),
			Box::new(m20251220_000000_library_view_mode::Migration),
			Box::new(m20251229_185620_fancy_animations_pref::Migration),
			Box::new(m20251229_200000_thumbnail_placeholder_style_pref::Migration),
			Box::new(m20260108_000000_add_series_metadata_fields::Migration),
			Box::new(m20260116_000000_rewrite_media_annotations::Migration),
			Box::new(m20260118_204601_add_bookmark_created_at::Migration),
			Box::new(m20260128_000000_add_library_type::Migration),
			Box::new(m20260207_000000_metadata_provider_integration::Migration),
			Box::new(m20260220_000000_user_avatar_path::Migration),
			Box::new(m20260307_000000_library_skip_book_overview::Migration),
			Box::new(m20260311_000000_scheduled_jobs_redesign::Migration),
			Box::new(m20260404_185829_add_name_indexes::Migration),
			Box::new(m20260406_000000_add_kobo_sync_sessions::Migration),
			Box::new(m20260505_231341_jwt_secrets::Migration),
			Box::new(m20260519_192218_reading_sessions_v2::Migration),
			Box::new(m20260523_220757_rename_registered_reading_devices::Migration),
			Box::new(m20260525_165704_roundness_preference::Migration),
			Box::new(m20260601_000000_add_scanned_directory::Migration),
			Box::new(m20260603_164540_thumbnail_roundness_preference::Migration),
			Box::new(m20260613_000000_add_series_path_index::Migration),
			Box::new(m20260617_200820_rm_thumbnails_in_headers_pref::Migration),
			Box::new(m20260702_000000_metadata_fetch_partial_results::Migration),
			Box::new(m20260804_000000_smart_list_role_to_integer::Migration),
			Box::new(m20260811_182550_library_access::Migration),
			Box::new(m20260813_151835_library_oidc_groups::Migration),
			Box::new(m20260813_220807_user_oidc_groups::Migration),
			Box::new(m20260815_205755_avatar_image_metadata::Migration),
			Box::new(m20260816_000000_drop_legacy_epubcfi::Migration),
			Box::new(m20260830_015110_oneshots::Migration),
			Box::new(m20260921_153128_remove_server_owner::Migration),
			Box::new(m20260928_173434_bookmark_and_annotation_fks_to_session::Migration),
			Box::new(m20261006_152724_journal_entries::Migration),
			Box::new(m20261006_225247_reading_devices::Migration),
			Box::new(m20261025_235745_drop_navigation_user_prefs::Migration),
			Box::new(m20260930_000000_media_library::Migration),
			Box::new(m20260930_000001_virtual_series::Migration),
			Box::new(m20260930_000002_organization_mode::Migration),
			Box::new(m20261208_192120_roles_to_integers::Migration),
		];

		// TODO(sea-orm): remove along with `Transactional` band-aid
		migrations
			.into_iter()
			.map(|m| Box::new(Transactional(m)) as Box<dyn MigrationTrait>)
			.collect()
	}
}
