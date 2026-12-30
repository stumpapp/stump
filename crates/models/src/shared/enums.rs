use async_graphql::Enum;
use sea_orm::{DeriveActiveEnum, EnumIter, prelude::*};
use serde::{Deserialize, Serialize};
use strum::{Display, EnumString};

/// The role of an author in relation to a work or series
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum AuthorRole {
	Primary,
	CoAuthor,
}

/// The different roles a user may have for a role-based access control system scoped
/// to a specific entity
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Clone,
	Default,
	Enum,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
)]
#[sea_orm(rs_type = "i32", db_type = "Integer")]
pub enum AccessRole {
	#[default]
	Reader = 1,
	Writer = 2,
	CoCreator = 3,
}

// #[derive(
// 	Eq,
// 	Copy,
// 	Hash,
// 	Debug,
// 	Clone,
// 	Default,
// 	EnumIter,
// 	PartialEq,
// 	Serialize,
// 	Deserialize,
// 	DeriveActiveEnum,
// 	Enum,
// 	EnumString,
// 	Display,
// )]
// #[sea_orm(
// 	rs_type = "String",
// 	rename_all = "SCREAMING_SNAKE_CASE",
// 	db_type = "String(StringLen::None)"
// )]
// #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
// #[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
// pub enum DeviceKind {
// 	EbookReader,
// 	Phone,
// 	Tablet,
// 	#[default]
// 	Unknown,
// }

/// The visibility of a shareable entity
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Clone,
	Default,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	Enum,
	EnumString,
	Display,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum EntityVisibility {
	Public,
	Shared,
	#[default]
	Private,
}

/// The different statuses a file reference can have
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Clone,
	Default,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	EnumString,
	Display,
	Enum,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum FileStatus {
	Unknown,
	#[default]
	Ready,
	Unsupported,
	Error,
	Missing,
}

impl FileStatus {
	pub fn is_recovered_if_present(&self) -> bool {
		matches!(self, FileStatus::Missing | FileStatus::Unknown)
	}
}

impl From<FileStatus> for String {
	fn from(val: FileStatus) -> Self {
		val.to_string()
	}
}

// TODO(reading-goals): continue brainstorming

// pub enum GoalMetric {
// 	BooksFinished,
// 	ReadingElapsedSeconds,
// 	ReadingDays,
// 	// PagesRead would be cool
// }
//
// pub enum GoalPeriod {
// 	// Custom, ?? or None??
// 	Day,
// 	Week,
// 	Month,
// 	Year,
// }

// ^ brainstorming for a future with goals, my current thoughts are that these
// would be in some kind of reading_goal::Model so we could do e.g.:
// - "finish a book once a month"
//   ^ GoalMetric::BooksFinished + GoalPeriod::Month + target=1 + recurrence???
// - "read 30 books this year" vs "read 30 books every year"
//   ^ GoalMetric::BooksFinished + GoalPeriod::Year + target=30 + no recurrence??
//     kinda same as first, the diff is in semantic of recurrence ig
// - "read 15 minutes a day"
//    ^ GoalMetric::ReadingElapsedSeconds + GoalPeriod::Day + target=15*60 + recurrence??
// - "journal 5 days a week"
//    ^ GoalMetric::JournalDays??JournalEntries?? + GoalPeriod::Week + target=5 + recurrence??
//
// mostly trying to think of goals and work backwards, and this all
// is assuming the goal model has e.g.:
// - start_date / option(end_date)
// - metric (GoalMetric)
// - target (big num??)
//
// the ergonomics of repr both instance (e.g., read 30 books this year) vs recurring
// (read 30 books every year) is awkward. maybe a recurrence flag? but then like what is
// GoalPeriod::Day without recurrence? surely nobody would have a single day goal lol
// i don't care about supporting that, at the very least.

/// The different types of layouts a client-side interface might present to a user
/// for a collection of items
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Clone,
	EnumIter,
	Enum,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum InterfaceLayout {
	Grid,
	Table,
}

/// The roundness of certain UI elements in the client interface, such as cards, buttons, inputs, etc
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Default,
	Clone,
	EnumIter,
	Enum,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum InterfaceRoundness {
	None,
	#[default]
	Normal,
	Rounded,
	Pill,
}

/// The style of placeholder to use for thumbnails while they are loading
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Default,
	Clone,
	EnumIter,
	Enum,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ThumbnailPlaceholderStyle {
	#[default]
	Grayscale,
	AverageColor,
	Colorful,
	Thumbhash,
}

#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Default,
	Clone,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	Enum,
	EnumString,
	Display,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JobStatus {
	Running,
	Paused,
	Completed,
	Cancelled,
	Failed,
	#[default]
	Queued,
}

impl JobStatus {
	/// A helper function to determine if a job status is resolved. A job is considered
	/// resolved if it is in a final state (Completed, Cancelled, or Failed).
	pub fn is_resolved(&self) -> bool {
		matches!(
			self,
			JobStatus::Completed | JobStatus::Cancelled | JobStatus::Failed
		)
	}

	/// A helper function to determine if a job status is successful. A job is considered
	/// successful if it is in a Completed state.
	pub fn is_success(&self) -> bool {
		matches!(self, JobStatus::Completed)
	}

	/// A helper function to determine if a job status is pending. A job is considered pending
	/// if it is in a Running, Paused, or Queued state.
	pub fn is_pending(&self) -> bool {
		matches!(
			self,
			JobStatus::Running | JobStatus::Paused | JobStatus::Queued
		)
	}
}

// TODO: rename these terrible things:
// - FirstFolderOnly?
// - FolderPerSeries?
/// The different patterns a library may be organized by
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Default,
	Clone,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	Enum,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LibraryPattern {
	#[default]
	SeriesBased,
	CollectionBased,
}

#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Default,
	Clone,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	Enum,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SeriesKind {
	#[default]
	Filesystem,
	Virtual,
}

#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Clone,
	Default,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	Enum,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OrganizationMode {
	#[default]
	Filesystem,
	Metadata,
}

#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Default,
	Clone,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	Enum,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LibraryViewMode {
	#[default]
	Series,
	Books,
}

/// The type of content a library contains
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Default,
	Clone,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	Enum,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LibraryType {
	Comic,
	Manga,
	Book,
	LightNovel,
	Manhwa,
	#[default]
	Mixed,
	WebNovel,
	Webtoon,
}

#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Default,
	Clone,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	Enum,
	EnumString,
	Display,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LogLevel {
	Error,
	Warn,
	#[default]
	Info,
	Debug,
}

#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Default,
	Clone,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	Enum,
	EnumString,
	Display,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MetadataFetchStatus {
	AwaitingReview,
	#[default]
	NotStarted,
	InProgress,
	Fetched,
	Matched,
	NoMatch,
	Failed,
	RateLimited,
}

/// The supported external metadata providers
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Clone,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	EnumString,
	Display,
	Enum,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum MetadataProvider {
	/// Hardcover (https://hardcover.app)
	Hardcover,
	/// ComicVine (https://comicvine.gamespot.com/api/)
	ComicVine,
}

impl MetadataProvider {
	/// Returns the library types that this provider has meaningful coverage for
	pub fn supported_library_types(&self) -> &'static [LibraryType] {
		match self {
			// TODO: Determine the exact coverage of Hardcover
			Self::Hardcover => &[
				LibraryType::Book,
				LibraryType::Manga,
				LibraryType::LightNovel,
			],
			Self::ComicVine => &[LibraryType::Comic],
		}
	}
}

impl LibraryType {
	pub fn has_provider_overlap(&self, provider: &MetadataProvider) -> bool {
		match self {
			Self::Mixed => true,
			other => provider.supported_library_types().contains(other),
		}
	}
}

/// An enum representing the different types of metadata resets that can occur,
/// which manifest differently depending on the context
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Clone,
	PartialEq,
	Serialize,
	Deserialize,
	Enum,
	EnumString,
	Display,
)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MetadataResetImpact {
	/// A reset which affects one or more series depending on context:
	/// - When mutating a library, will reset all series metadata
	/// - When mutating a series, will reset all its own metadata
	Series,
	/// A reset which affects one or more books depending on context:
	/// - When mutating a library, will reset all book metadata in all
	///   library's series
	/// - When mutating a series, will reset all its own books
	/// - When mutating a book, will reset all its own metadata
	Books,
	/// A reset which affects multiple different entities (series, books) depending on context:
	/// - When mutating a library, will reset all metadata in all library's series and books
	/// - When mutating a series, will reset all its own metadata and books
	Everything,
}

/// The different reading directions supported by any Stump reader
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Clone,
	Default,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	Enum,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReadingDirection {
	#[default]
	Ltr,
	Rtl,
}

/// the different reading statuses a book can be categorized as based on a user's
/// reading sessions
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Clone,
	Default,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	Enum,
	Display,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReadingStatus {
	/// there is an active reading session for this book. it may or may not have been completed in
	/// the past, this is strictly about the presence of an active session
	#[default]
	Reading,
	/// there is at least one completed readthrough for this book
	Finished,
	/// a user actively started reading a book but decided not to finish it (i.e., dnf-ing a book)
	Abandoned,
	/// no sessions have been recorded for this book
	NotStarted,
}

impl From<ReadingStatus> for String {
	fn from(val: ReadingStatus) -> Self {
		val.to_string()
	}
}

/// The different ways an image may be scaled to fit a reader's viewport
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Clone,
	Default,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	Enum,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReadingImageScaleFit {
	#[default]
	Height,
	Width,
	Auto,
	#[serde(alias = "ORIGINAL")]
	None,
}

/// The different reading modes supported by any Stump reader
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Clone,
	Default,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	Enum,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReadingMode {
	#[default]
	Paged,
	ContinuousVertical,
	ContinuousHorizontal,
}

#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Clone,
	Default,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	Enum,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SupportedFont {
	AtkinsonHyperlegibleNext,
	Bitter,
	Charis,
	HinaMincho,
	#[default]
	Inter,
	LibreBaskerville,
	Literata,
	Nunito,
	OpenDyslexic,
	// TODO(383): Support custom fonts
	// Custom(String),
}

/// The permissions a user may be granted
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Clone,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	Enum,
	EnumString,
	Display,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum UserPermission {
	/// Grant access to the GraphQL playground interface
	AccessGraphQLPlayground,
	/// Grant access to read/create their own API keys
	AccessApiKeys,
	/// Grant access to the koreader sync feature
	AccessKoreaderSync,
	/// Grant access to the kobo sync feature
	AccessKoboSync,
	///TODO: Expand permissions for bookclub + smartlist
	/// Grant access to the book club feature
	AccessBookClub,
	/// Grant access to create a book club (access book club)
	CreateBookClub,
	/// Grant user access to change **their own** password
	ChangePassword,
	/// Grant user access to change **their own** username
	ChangeUsername,
	/// Grant user access to change **their own** avatar
	ChangeAvatar,
	/// Grant access to read any emailers in the system
	EmailerRead,
	/// Grant access to create an emailer
	EmailerCreate,
	/// Grant access to manage an emailer
	EmailerManage,
	/// Grant access to send an email
	EmailSend,
	/// Grant access to send an arbitrary email, bypassing any registered device requirements
	EmailArbitrarySend,
	/// Grant access to access the smart list feature. This includes the ability to create and edit smart lists
	AccessSmartList,
	/// Grant access to access the file explorer
	FileExplorer,
	/// Grant access to upload files to a library
	UploadFile,
	/// Grant access to download files from a library
	DownloadFile,
	/// Grant access to create a library
	CreateLibrary,
	/// Grant access to edit basic details about the library
	EditLibrary,
	/// Grant access to scan the library for new files
	ScanLibrary,
	/// Grant access to manage the library (scan,edit,manage relations)
	ManageLibrary,
	/// Grant access to edit thumbnails for media/series
	EditThumbnails,
	/// Grants access to edit any existing metadata for media/series. This will only
	/// be applied to the database-level metadata.
	EditMetadata,
	/// Grants access to write back the database-level metadata for media/series.
	/// This should be treated with caution, as technically it would allow for
	/// overwriting existing metadata at the file-level
	WriteBackMetadata,
	/// Grant access to delete the library (manage library)
	DeleteLibrary,
	/// Grant access to read users.
	///
	/// Note that this is explicitly for querying users via user-specific endpoints.
	/// This would not affect relational queries, such as members in a common book club.
	ReadUsers,
	/// Grant access to create managed user accounts
	CreateUser,
	/// Grant access to update another user account, excluding preferences
	UpdateUser,
	/// Grant access to delete another user
	DeleteUser,
	/// Grant access to lock another user, preventing them from logging in until an admin unlocks them
	LockUser,
	/// Grant access to view and manage active sessions and auth tokens for other users
	ManageUserSessions,
	/// Grant access to manage users (create, edit, delete, etc)
	ManageUsers,
	/// Grant access to read notifiers
	ReadNotifier,
	/// Grant access to create a notifier
	CreateNotifier,
	/// Grant access to manage a notifier
	ManageNotifier,
	/// Grant access to delete a notifier
	DeleteNotifier,
	/// Grant access to read/subscribe to server-side events (job progress, media updates, etc.)
	ReadEvents,
	/// Grant access to read background job history and status
	ReadBackgroundJobs,
	/// Grant access to manage background jobs (cancel, delete history/logs)
	ManageBackgroundJobs,
	/// Grant access to read scheduled background job configuration
	ReadScheduledBackgroundJobs,
	/// Grant access to manage scheduled background job configuration (create, update, delete)
	ManageScheduledBackgroundJobs,
	/// Grant access to read metadata fetch statuses
	MetadataFetchRecordRead,
	/// Grant access to manage metadata fetch statuses (accept matches, etc)
	MetadataFetchRecordManage,
	/// Grant access to read metadata provider configurations
	MetadataProviderRead,
	/// Grant access to manage metadata provider configurations (create, update, delete)
	MetadataProviderManage,
	/// Grant access to read application-level logs, e.g. job logs
	ReadPersistedLogs,
	/// Grant access to read system logs
	ReadSystemLogs,
	/// Grant access to view all smart lists, even those they don't have explicit access to
	ViewAllSmartLists,
	/// Grant moderator-level powers across all book clubs (edit/delete any message,
	/// lock/pin/create/archive discussions, see private clubs they're not a member of)
	ModerateBookClubs,
	/// Grant admin-level powers across all book clubs (everything ModerateBookClubs
	/// grants, plus suggestion administration)
	ManageBookClubs,
	/// Grant access to manage the server. This is effectively full access and encompasses all other permissions
	ManageServer,
}

/// The kind of a scheduled job, aligned with the config variants
#[derive(
	Eq,
	Copy,
	Hash,
	Debug,
	Clone,
	Default,
	EnumIter,
	PartialEq,
	Serialize,
	Deserialize,
	DeriveActiveEnum,
	EnumString,
	Display,
	Enum,
)]
#[sea_orm(
	rs_type = "String",
	rename_all = "SCREAMING_SNAKE_CASE",
	db_type = "String(StringLen::None)"
)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ScheduledJobKind {
	/// Scan one or more libraries on a cron schedule
	#[default]
	LibraryScan,
	/// Retry fetching metadata for records that were rate-limited or failed
	MetadataRetry,
}
