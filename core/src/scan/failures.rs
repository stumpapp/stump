//! Files a scan could not turn into books, kept per library so they can be listed and fixed.
//!
//! Broken downloads are never stored as media, so without this they only show up as error
//! lines in the job logs, again on every scan.

use std::{
	path::{Path, PathBuf},
	time::{SystemTime, UNIX_EPOCH},
};

use async_graphql::{Enum, SimpleObject};
use sea_orm::{
	ConnectionTrait, DatabaseConnection,
	sea_query::{Alias, Expr, ExprTrait, OnConflict, Order, Query},
};
use serde::{Deserialize, Serialize};

use crate::fs_utils::ContentType;

const TABLE: &str = "scan_failures";

/// Why a file could not be read
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum ScanFailureKind {
	/// The extension says archive, the content is something else (e.g. a single JPEG)
	NotAnArchive,
	/// The file is an archive, but a damaged one (e.g. a truncated download)
	InvalidArchive,
	/// Anything else, like a permission error or an empty archive
	Unreadable,
}

impl ScanFailureKind {
	fn as_str(self) -> &'static str {
		match self {
			Self::NotAnArchive => "NOT_AN_ARCHIVE",
			Self::InvalidArchive => "INVALID_ARCHIVE",
			Self::Unreadable => "UNREADABLE",
		}
	}

	fn parse(value: &str) -> Self {
		match value {
			"NOT_AN_ARCHIVE" => Self::NotAnArchive,
			"INVALID_ARCHIVE" => Self::InvalidArchive,
			_ => Self::Unreadable,
		}
	}

	/// Classifies the error a book build failed with
	pub fn from_error(error: &str) -> Self {
		let error = error.to_lowercase();
		if error.contains("not supported") {
			Self::NotAnArchive
		} else if error.contains("zip")
			|| error.contains("rar")
			|| error.contains("archive")
		{
			Self::InvalidArchive
		} else {
			Self::Unreadable
		}
	}
}

/// A file that could not be read during a scan
#[derive(Debug, Clone, Serialize, SimpleObject)]
pub struct ScanFailure {
	pub path: String,
	pub library_id: String,
	pub kind: ScanFailureKind,
	/// The error message, or for [`ScanFailureKind::NotAnArchive`] the actual content type
	pub detail: Option<String>,
	pub size: Option<i64>,
	/// Unix seconds of the first scan that failed on this file
	pub first_seen: i64,
	/// Unix seconds of the latest scan that failed on this file
	pub last_seen: i64,
}

/// One failure to record
pub struct NewScanFailure {
	pub path: PathBuf,
	pub kind: ScanFailureKind,
	pub detail: Option<String>,
}

impl NewScanFailure {
	/// A file whose content is not a supported archive, with its sniffed content type
	pub fn not_an_archive(path: PathBuf) -> Self {
		// The content type is sniffed when recording, off the async runtime
		Self {
			path,
			kind: ScanFailureKind::NotAnArchive,
			detail: None,
		}
	}

	/// A file whose book build failed with the given error
	pub fn from_error(path: PathBuf, error: &str) -> Self {
		Self {
			path,
			kind: ScanFailureKind::from_error(error),
			detail: Some(error.to_string()),
		}
	}
}

fn now() -> i64 {
	SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|d| d.as_secs() as i64)
		.unwrap_or_default()
}

fn file_size(path: &Path) -> Option<i64> {
	std::fs::metadata(path).ok().map(|m| m.len() as i64)
}

/// Stores failures, keeping the first time a file was seen failing. Errors are only logged,
/// a scan never fails because its failures could not be stored
pub async fn record<C: ConnectionTrait>(
	conn: &C,
	library_id: &str,
	failures: Vec<NewScanFailure>,
) {
	if failures.is_empty() {
		return;
	}
	let seen = now();
	let rows = tokio::task::spawn_blocking(move || {
		failures
			.into_iter()
			.map(|f| {
				let size = file_size(&f.path);
				let detail = match (f.kind, f.detail) {
					(ScanFailureKind::NotAnArchive, None) => {
						Some(ContentType::from_path(&f.path).mime_type())
					},
					(_, detail) => detail,
				};
				(f.path.to_string_lossy().to_string(), f.kind, detail, size)
			})
			.collect::<Vec<_>>()
	})
	.await
	.unwrap_or_default();

	// 7 values per row, well below the SQLite bind limit
	for chunk in rows.chunks(100) {
		let mut insert = Query::insert();
		insert.into_table(Alias::new(TABLE)).columns([
			Alias::new("path"),
			Alias::new("library_id"),
			Alias::new("kind"),
			Alias::new("detail"),
			Alias::new("size"),
			Alias::new("first_seen"),
			Alias::new("last_seen"),
		]);
		// A path can only appear once per upsert statement on Postgres
		let mut seen_paths = std::collections::HashSet::new();
		for (path, kind, detail, size) in chunk {
			if !seen_paths.insert(path.clone()) {
				continue;
			}
			insert.values_panic([
				path.clone().into(),
				library_id.into(),
				kind.as_str().into(),
				detail.clone().into(),
				(*size).into(),
				seen.into(),
				seen.into(),
			]);
		}
		insert.on_conflict(
			OnConflict::column(Alias::new("path"))
				.update_columns([
					Alias::new("library_id"),
					Alias::new("kind"),
					Alias::new("detail"),
					Alias::new("size"),
					Alias::new("last_seen"),
				])
				.to_owned(),
		);
		if let Err(error) = conn.execute(&insert).await {
			tracing::error!(?error, "Failed to record scan failures");
		}
	}
}

/// Forgets failures of files that are books now, or that are gone from disk
pub async fn prune(conn: &DatabaseConnection, library_id: &str) {
	let fixed = Query::delete()
		.from_table(Alias::new(TABLE))
		.and_where(Expr::col(Alias::new("library_id")).eq(library_id))
		.and_where(
			Expr::col(Alias::new("path")).in_subquery(
				Query::select()
					.column(Alias::new("path"))
					.from(Alias::new("media"))
					.and_where(Expr::col(Alias::new("library_id")).eq(library_id))
					.and_where(Expr::col(Alias::new("deleted_at")).is_null())
					.to_owned(),
			),
		)
		.to_owned();
	if let Err(error) = conn.execute(&fixed).await {
		tracing::error!(?error, "Failed to prune fixed scan failures");
	}

	let paths = match list(conn, library_id).await {
		Ok(failures) => failures.into_iter().map(|f| f.path).collect::<Vec<_>>(),
		Err(error) => {
			tracing::error!(?error, "Failed to load scan failures");
			return;
		},
	};
	let gone = tokio::task::spawn_blocking(move || {
		paths
			.into_iter()
			.filter(|p| !Path::new(p).exists())
			.collect::<Vec<_>>()
	})
	.await
	.unwrap_or_default();
	for chunk in gone.chunks(500) {
		let delete = Query::delete()
			.from_table(Alias::new(TABLE))
			.and_where(Expr::col(Alias::new("path")).is_in(chunk.to_vec()))
			.to_owned();
		if let Err(error) = conn.execute(&delete).await {
			tracing::error!(?error, "Failed to prune missing scan failures");
		}
	}
}

/// All failures of a library, ordered by path
pub async fn list<C: ConnectionTrait>(
	conn: &C,
	library_id: &str,
) -> Result<Vec<ScanFailure>, sea_orm::DbErr> {
	let select = Query::select()
		.columns([
			Alias::new("path"),
			Alias::new("library_id"),
			Alias::new("kind"),
			Alias::new("detail"),
			Alias::new("size"),
			Alias::new("first_seen"),
			Alias::new("last_seen"),
		])
		.from(Alias::new(TABLE))
		.and_where(Expr::col(Alias::new("library_id")).eq(library_id))
		.order_by(Alias::new("path"), Order::Asc)
		.to_owned();
	let rows = conn.query_all(&select).await?;
	rows.into_iter()
		.map(|row| {
			Ok(ScanFailure {
				path: row.try_get("", "path")?,
				library_id: row.try_get("", "library_id")?,
				kind: ScanFailureKind::parse(&row.try_get::<String>("", "kind")?),
				detail: row.try_get("", "detail")?,
				size: row.try_get("", "size")?,
				first_seen: row.try_get("", "first_seen")?,
				last_seen: row.try_get("", "last_seen")?,
			})
		})
		.collect()
}
