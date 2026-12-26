pub mod api_key;
pub mod author;
pub mod book_club;
pub mod book_club_book;
pub mod book_club_book_suggestion;
pub mod book_club_discussion;
pub mod book_club_discussion_message;
pub mod book_club_invitation;
pub mod book_club_member;
pub mod bookmark;
pub mod custom_emoji;
pub mod directory_listing;
pub mod email_device;
pub mod emailer;
pub mod emailer_send_record;
pub mod epub;
pub mod job;
pub mod job_schedule_config;
pub mod library;
pub mod library_config;
pub mod library_scan_record;
pub mod log;
pub mod media;
pub mod media_annotation;
pub mod media_metadata;
pub mod media_metadata_overview;
pub mod metadata_fetch_record;
pub mod missing_entity;
pub mod notifier;
pub mod reading_list;
pub mod reading_list_item;
pub mod reading_session;
pub mod reading_stats;
pub mod reading_timeline;
pub mod readthrough_record;
pub mod resume_reading_cursor;
pub mod series;
pub mod series_metadata;
pub mod smart_list_item;
pub mod smart_list_view;
pub mod smart_lists;
pub mod stats;
pub mod tag;
pub mod user;
pub mod user_login_activity;
pub mod user_preferences;

use models::entity::media as media_entity;
use sea_orm::{
	Condition, ExprTrait,
	sea_query::{Expr, Func},
};
use stump_core::media::format::readium_extensions;

/// Build a case-insensitive SQL condition matching media rows with Readium-capable extensions.
pub(crate) fn readium_extension_condition() -> Condition {
	let exts = readium_extensions();
	if exts.is_empty() {
		Condition::all().add(Expr::val(false))
	} else {
		Condition::all().add(
			Expr::expr(Func::lower(Expr::col(media_entity::Column::Extension)))
				.is_in(exts),
		)
	}
}
