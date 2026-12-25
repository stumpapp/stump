use std::{env, time::Duration};

use migrations::{Migrator, MigratorTrait};
use schematic::{Config, ConfigLoader};
use sea_orm::sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sea_orm::{
	self, DatabaseBackend, DatabaseConnection, FromQueryResult, SqlxSqliteConnector,
};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::{CoreError, config::StumpConfig};

pub const FORCE_RESET_KEY: &str = "FORCE_DB_RESET";

/// A slightly lower max number of binding params for SQL queries, I believe
/// the default is 999
pub const SQLITE_BIND_LIMIT: usize = 900;
// TODO: expose fn that intakes conn to determine if sqlite v postgres and return diff values

const DB_URL_KEY: &str = "STUMP_DB_URL";

#[derive(Config)]
#[config(env_prefix = "STUMP_DB_")]
struct ConnectionConfig {
	#[setting(default = "localhost")]
	pub host: String,
	#[setting(default = 5432)]
	pub port: u16,
	#[setting(default = "stump")]
	pub name: String,
	#[setting(default = "stump")]
	pub user: String,
	#[setting(validate = schematic::validate::min_length(1))]
	pub password: String,
	// ^ schematic uses default impl if missing by default, which is honestly kinda
	// annoying. so instead ive added a basic validation rule
}

impl ConnectionConfig {
	pub fn to_database_url(&self) -> String {
		// Percent-encode the password so special characters don't break the URL
		let encoded_password = urlencoding::encode(&self.password);
		format!(
			"postgresql://{}:{encoded_password}@{}:{}/{}",
			self.user, self.host, self.port, self.name
		)
	}
}

fn resolve_database_url(config: &StumpConfig) -> String {
	// A full url takes highest precedence (and works for both postgres:// and sqlite://)
	if let Ok(url) = env::var(DB_URL_KEY) {
		return url;
	}

	if let Ok(loaded) = ConfigLoader::<ConnectionConfig>::new().load() {
		return loaded.config.to_database_url();
	}

	let config_dir = config.config_directory();
	if let Some(path) = config.db_path.clone() {
		format!("sqlite://{path}/stump.db?mode=rwc")
	} else if cfg!(debug_assertions) {
		format!("sqlite://{}/dev.db?mode=rwc", env!("CARGO_MANIFEST_DIR"))
	} else {
		format!("sqlite://{}/stump.db?mode=rwc", config_dir.display())
	}
}

pub async fn connect(config: &StumpConfig) -> Result<DatabaseConnection, CoreError> {
	let connection_url = resolve_database_url(config);

	let connection = if connection_url.starts_with("sqlite://") {
		tracing::debug!("SQLite connection detected");
		let options = SqliteConnectOptions::from_str(&connection_url)
			.map_err(|e| {
				CoreError::InternalError(format!("Invalid SQLite connection string: {e}"))
			})?
			// TODO(482): support this:
			// - add indexes (e.g., create index media_name on media (name collate NATURALSORT))
			// - maybe some sql magic (e.g., update sqlite_master set sql = replace(sql, 'collate NOCASE', 'collate NATURALSORT') WHERE type = 'table' AND name IN (...))
			// - will need to verify ^ doesn't break comparisons where case matters, though
			.collation("NATURALSORT", natord::compare)
			// TODO(sqlite): do proper eval for NORMAL synchronous mode
			// .synchronous(SqliteSynchronous::Normal)
			.busy_timeout(Duration::from_secs(config.db_timeout_secs));
		let pool = SqlitePoolOptions::new()
			.max_connections(config.max_db_connections.max(1))
			.acquire_timeout(Duration::from_secs(config.db_timeout_secs))
			.connect_with(options)
			.await
			.map_err(|e| {
				CoreError::InternalError(format!("Failed to connect to SQLite: {e}"))
			})?;
		SqlxSqliteConnector::from_sqlx_sqlite_pool(pool)
	} else {
		tracing::debug!("Postgres connection detected");
		// The sqlx default of 10 connections starves concurrent scans and API requests
		let connect_options = sea_orm::ConnectOptions::new(connection_url)
			.max_connections(config.max_db_connections.max(1))
			.min_connections(2)
			.acquire_timeout(Duration::from_secs(config.db_timeout_secs))
			.to_owned();
		sea_orm::Database::connect(connect_options).await?
	};

	let force_reset = match env::var(FORCE_RESET_KEY) {
		Ok(value) => value == "true",
		Err(error) => {
			tracing::warn!(
				?error,
				"Failed to read `{FORCE_RESET_KEY}` environment variable"
			);
			false
		},
	};

	if force_reset && cfg!(debug_assertions) {
		if connection.get_database_backend() == DatabaseBackend::Sqlite {
			tracing::debug!("Forcing database reset");
			Migrator::down(&connection, None).await?;
		} else {
			tracing::warn!("Force reset is only supported for SQLite");
			return Err(CoreError::DatabaseResetNotAllowed);
		}
	} else if force_reset {
		tracing::warn!("You can only force a reset in debug mode as a safety measure");
		return Err(CoreError::DatabaseResetNotAllowed);
	}

	Migrator::up(&connection, None).await?;
	ensure_performance_indexes(&connection).await;

	Ok(connection)
}

/// Indexes for columns the scanner and the API filter or join on, which the schema does not
/// index yet. Neither Postgres nor SQLite index foreign keys on their own, so `media_tags` was
/// scanned completely for every book, and `media.path` lookups read the whole media table.
///
/// They are created outside of the migration history on purpose: the database stays usable by an
/// unpatched Stump, which would refuse to start on a migration it does not know.
const PERFORMANCE_INDEXES: &[(&str, &str, &str)] = &[
	("idx_media_path", "media", "path"),
	("idx_media_tags_media_id", "media_tags", "media_id"),
	("idx_media_tags_tag_id", "media_tags", "tag_id"),
	("idx_series_tags_series_id", "series_tags", "series_id"),
	("idx_series_tags_tag_id", "series_tags", "tag_id"),
	("idx_library_tags_library_id", "library_tags", "library_id"),
	("idx_library_configs_library_id", "library_configs", "library_id"),
	("idx_favorite_media_media_id", "favorite_media", "media_id"),
	("idx_bookmarks_media_id", "bookmarks", "media_id"),
	("idx_media_annotations_media_id", "media_annotations", "media_id"),
	("idx_reviews_media_id", "reviews", "media_id"),
	("idx_journal_entries_media_id", "journal_entries", "media_id"),
];

async fn ensure_performance_indexes(conn: &DatabaseConnection) {
	use sea_orm::ConnectionTrait;

	for (name, table, column) in PERFORMANCE_INDEXES {
		let sql = format!("CREATE INDEX IF NOT EXISTS {name} ON {table} ({column})");
		let start = std::time::Instant::now();
		match conn.execute_unprepared(&sql).await {
			Ok(_) => tracing::debug!(name, elapsed = ?start.elapsed(), "Ensured index"),
			Err(error) => tracing::warn!(?error, name, "Failed to create index"),
		}
	}
}

pub async fn connect_at(path: &str) -> Result<DatabaseConnection, CoreError> {
	let connection = sea_orm::Database::connect(path).await?;
	Migrator::up(&connection, None).await?;
	Ok(connection)
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct CountQueryReturn {
	pub count: i64,
}

// TODO: Use strum, maybe move to models::shared::enums?

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum JournalMode {
	#[serde(alias = "wal")]
	#[default]
	WAL,
	#[serde(alias = "delete")]
	DELETE,
}

impl AsRef<str> for JournalMode {
	fn as_ref(&self) -> &str {
		match self {
			Self::WAL => "WAL",
			Self::DELETE => "DELETE",
		}
	}
}

impl FromStr for JournalMode {
	type Err = String;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		match s.to_uppercase().as_str() {
			"WAL" => Ok(Self::WAL),
			"DELETE" => Ok(Self::DELETE),
			_ => Err(format!("Invalid or unsupported journal mode: {s}")),
		}
	}
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalModeQueryResult {
	pub journal_mode: JournalMode,
}

impl FromQueryResult for JournalModeQueryResult {
	fn from_query_result(
		res: &sea_orm::QueryResult,
		_pre: &str,
	) -> Result<Self, sea_orm::DbErr> {
		let journal_mode = match res.try_get::<String>("", "journal_mode") {
			Ok(value) => JournalMode::from_str(value.as_str()).unwrap_or_default(),
			_ => {
				tracing::warn!("No journal mode found! Defaulting to WAL assumption");
				JournalMode::default()
			},
		};

		Ok(Self { journal_mode })
	}
}

/// Splits a vector of items into chunks of at most [`SQLITE_BIND_LIMIT`]
pub fn chunk_vec_into<T, F, R>(items: Vec<T>, map_fn: F) -> Vec<R>
where
	F: Fn(Vec<T>) -> R,
	T: Clone,
{
	if items.is_empty() {
		return vec![];
	}

	items
		.chunks(SQLITE_BIND_LIMIT)
		.map(|chunk| map_fn(chunk.to_vec()))
		.collect()
}

/// Return an estimated batch size for inserts based on the number of parameters per row.
/// This is to reduce query complexity and avoid shit like "too many SQL variables"
pub fn get_insert_batch_size(param_count: usize) -> usize {
	SQLITE_BIND_LIMIT / param_count
}
