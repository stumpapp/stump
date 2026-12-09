use std::path::PathBuf;

use axum::{
	Extension, Router,
	extract::{Path, Query, State},
	http::HeaderMap,
	middleware,
	response::IntoResponse,
	routing::get,
};
use chrono::Utc;
use graphql::{data::AuthContext, pagination::OffsetPagination};
use models::{
	domain::reading_progress::compute_page_based_percentage,
	entity::{library, media, media_metadata, reading_session, series, series_metadata},
	services::reading_progress::{NormalizedProgression, upsert_reading_session},
	shared::image_processor_options::{ImageProcessorOptions, SupportedImageFormat},
};
use sea_orm::{ExprTrait, QueryOrder, QuerySelect, QueryTrait, prelude::*};
use serde::{Deserialize, Serialize};
use stump_core::{
	config::StumpConfig,
	fs_utils::ContentType,
	image::{GenericImageProcessor, ImageProcessor},
	media::processor::{extract_cover, get_page},
	opds::{
		v1_2::{
			entry::{IntoOPDSEntry, OPDSEntryBuilder, OpdsEntry},
			feed::{
				OPDSFeedBuilder, OPDSFeedBuilderPageParams, OPDSFeedBuilderParams,
				OpdsFeed,
			},
			link::{OpdsLink, OpdsLinkRel, OpdsLinkType},
			opensearch::OpdsOpenSearch,
		},
		v2_0::entity::OPDSPublicationEntity,
	},
};

use crate::{
	config::state::AppState,
	errors::{APIError, APIResult},
	middleware::auth::{api_key_middleware, auth_middleware},
	utils::{
		http::{ImageResponse, Xml},
		serve_media,
	},
};

pub(crate) fn mount(app_state: AppState) -> Router<AppState> {
	let primary_router = Router::new() //
		.route("/catalog", get(catalog))
		.route("/search", get(search_description))
		.route("/search/feed", get(search_feed))
		.route("/keep-reading", get(keep_reading))
		.nest(
			"/libraries",
			Router::new()
				.route("/", get(get_libraries))
				.route("/{id}", get(get_library_by_id))
				.route("/{id}/books", get(get_library_books)),
		)
		.nest(
			"/series",
			Router::new()
				.route("/", get(get_series))
				.route("/latest", get(get_latest_series))
				.route("/{id}", get(get_series_by_id)),
		)
		.nest(
			"/books",
			Router::new()
				.route("/", get(get_books))
				.route("/latest", get(get_latest_books))
				.route("/{id}/thumbnail", get(get_book_thumbnail))
				.route("/{id}/pages/{page}", get(get_book_page))
				.route("/{id}/file/{filename}", get(download_book)),
		);

	Router::new()
		.nest(
			"/v1.2",
			primary_router.clone().layer(middleware::from_fn_with_state(
				app_state.clone(),
				auth_middleware,
			)),
		)
		.nest(
			"/{api_key}/v1.2",
			primary_router.layer(middleware::from_fn_with_state(
				app_state,
				api_key_middleware,
			)),
		)
}

#[derive(Debug, Serialize, Deserialize)]
struct OPDSURLParams<D> {
	#[serde(flatten)]
	params: D,
	#[serde(default)]
	api_key: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct OPDSIDURLParams {
	id: String,
}

fn number_or_string_deserializer<'de, D>(deserializer: D) -> Result<i32, D::Error>
where
	D: serde::Deserializer<'de>,
{
	let value = String::deserialize(deserializer)?;
	value.parse::<i32>().map_err(serde::de::Error::custom)
}

#[derive(Debug, Serialize, Deserialize)]
struct OPDSPageURLParams {
	id: String,
	#[serde(deserialize_with = "number_or_string_deserializer")]
	page: i32,
}

#[derive(Debug, Serialize, Deserialize)]
struct OPDSFilenameURLParams {
	id: String,
	filename: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct OPDSSearchQuery {
	#[serde(default)]
	search: Option<String>,
}

fn catalog_url(ctx: &AppState, req_ctx: &AuthContext, path: &str) -> String {
	if let Some(api_key) = req_ctx.api_key() {
		format!("{}/opds/{}/v1.2/{}", ctx.config.base_path, api_key, path)
	} else {
		format!("{}/opds/v1.2/{}", ctx.config.base_path, path)
	}
}

fn service_url(ctx: &AppState, req_ctx: &AuthContext) -> String {
	if let Some(api_key) = req_ctx.api_key() {
		format!("{}/opds/{}/v1.2", ctx.config.base_path, api_key)
	} else {
		format!("{}/opds/v1.2", ctx.config.base_path)
	}
}

async fn catalog(
	State(ctx): State<AppState>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Xml> {
	let entries = vec![
		OpdsEntry::new(
			"keepReading".to_string(),
			Utc::now().into(),
			i18n::translate!(&req, "opds.keepReading.title").to_string(),
			None,
			Some(i18n::translate!(&req, "opds.keepReading.description").to_string()),
			None,
			Some(vec![OpdsLink {
				link_type: OpdsLinkType::Navigation,
				rel: OpdsLinkRel::Subsection,
				href: catalog_url(&ctx, &req, "keep-reading"),
			}]),
			None,
		),
		OpdsEntry::new(
			"allSeries".to_string(),
			Utc::now().into(),
			i18n::translate!(&req, "opds.allSeries.title").to_string(),
			None,
			Some(i18n::translate!(&req, "opds.allSeries.description").to_string()),
			None,
			Some(vec![OpdsLink {
				link_type: OpdsLinkType::Navigation,
				rel: OpdsLinkRel::Subsection,
				href: catalog_url(&ctx, &req, "series"),
			}]),
			None,
		),
		OpdsEntry::new(
			"latestSeries".to_string(),
			Utc::now().into(),
			i18n::translate!(&req, "opds.latestSeries.title").to_string(),
			None,
			Some(i18n::translate!(&req, "opds.latestSeries.description").to_string()),
			None,
			Some(vec![OpdsLink {
				link_type: OpdsLinkType::Navigation,
				rel: OpdsLinkRel::Subsection,
				href: catalog_url(&ctx, &req, "series/latest"),
			}]),
			None,
		),
		OpdsEntry::new(
			"allLibraries".to_string(),
			Utc::now().into(),
			i18n::translate!(&req, "opds.allLibraries.title").to_string(),
			None,
			Some(i18n::translate!(&req, "opds.allLibraries.description").to_string()),
			None,
			Some(vec![OpdsLink {
				link_type: OpdsLinkType::Navigation,
				rel: OpdsLinkRel::Subsection,
				href: catalog_url(&ctx, &req, "libraries"),
			}]),
			None,
		),
		OpdsEntry::new(
			"allBooks".to_string(),
			Utc::now().into(),
			i18n::translate!(&req, "opds.allBooks.title").to_string(),
			None,
			Some(i18n::translate!(&req, "opds.allBooks.description").to_string()),
			None,
			Some(vec![OpdsLink {
				link_type: OpdsLinkType::Navigation,
				rel: OpdsLinkRel::Subsection,
				href: catalog_url(&ctx, &req, "books"),
			}]),
			None,
		),
		OpdsEntry::new(
			"latestBooks".to_string(),
			Utc::now().into(),
			i18n::translate!(&req, "opds.latestBooks.title").to_string(),
			None,
			Some(i18n::translate!(&req, "opds.latestBooks.description").to_string()),
			None,
			Some(vec![OpdsLink {
				link_type: OpdsLinkType::Navigation,
				rel: OpdsLinkRel::Subsection,
				href: catalog_url(&ctx, &req, "books/latest"),
			}]),
			None,
		),
	];

	let links = vec![
		OpdsLink {
			link_type: OpdsLinkType::Navigation,
			rel: OpdsLinkRel::ItSelf,
			href: catalog_url(&ctx, &req, "catalog"),
		},
		OpdsLink {
			link_type: OpdsLinkType::Navigation,
			rel: OpdsLinkRel::Start,
			href: catalog_url(&ctx, &req, "catalog"),
		},
		OpdsLink {
			link_type: OpdsLinkType::Search,
			rel: OpdsLinkRel::Search,
			href: catalog_url(&ctx, &req, "search"),
		},
	];

	let feed = OpdsFeed::new(
		"root".to_string(),
		i18n::translate!(&req, "opds.catalog").to_string(),
		Some(links),
		entries,
	);

	Ok(Xml(feed.build()?))
}

async fn search_description(
	State(ctx): State<AppState>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Xml> {
	Ok(OpdsOpenSearch::new(Some(service_url(&ctx, &req)))
		.build()
		.map(Xml)?)
}

async fn keep_reading(
	State(ctx): State<AppState>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Xml> {
	let books = OPDSPublicationEntity::find_for_user(&req.user())
		.filter(reading_session::Column::UserId.eq(req.id()))
		.order_by_desc(reading_session::Column::UpdatedAt)
		.into_model::<OPDSPublicationEntity>()
		.all(ctx.conn.as_ref())
		.await?;

	let entries = futures_util::future::join_all(books.into_iter().map(|m| {
		OPDSEntryBuilder::<OPDSPublicationEntity>::new(m, req.api_key())
			.with_base_path(&ctx.config.base_path)
			.into_opds_entry()
	}))
	.await;

	let feed = OpdsFeed::new(
		"keepReading".to_string(),
		i18n::translate!(&req, "opds.keepReadingFeed").to_string(),
		Some(vec![
			OpdsLink {
				link_type: OpdsLinkType::Navigation,
				rel: OpdsLinkRel::ItSelf,
				href: catalog_url(&ctx, &req, "keep-reading"),
			},
			OpdsLink {
				link_type: OpdsLinkType::Navigation,
				rel: OpdsLinkRel::Start,
				href: catalog_url(&ctx, &req, "catalog"),
			},
		]),
		entries,
	);

	Ok(Xml(feed.build()?))
}

/// A handler for GET /opds/v1.2/libraries, accepts a `search` URL param
async fn get_libraries(
	State(ctx): State<AppState>,
	Query(OPDSSearchQuery { search }): Query<OPDSSearchQuery>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Xml> {
	let user = req.user();

	let libraries = library::Entity::find_for_user(&user)
		.apply_if(search, |query, search| {
			query.filter(library::Column::Name.contains(search))
		})
		.order_by_asc(library::Column::Name)
		.all(ctx.conn.as_ref())
		.await?;
	let entries = futures_util::future::join_all(libraries.into_iter().map(|l| {
		OPDSEntryBuilder::<library::Model>::new(l, req.api_key())
			.with_base_path(&ctx.config.base_path)
			.into_opds_entry()
	}))
	.await;

	let feed = OpdsFeed::new(
		"allLibraries".to_string(),
		i18n::translate!(&req, "opds.allLibraries.title").to_string(),
		Some(vec![
			OpdsLink {
				link_type: OpdsLinkType::Navigation,
				rel: OpdsLinkRel::ItSelf,
				href: catalog_url(&ctx, &req, "libraries"),
			},
			OpdsLink {
				link_type: OpdsLinkType::Navigation,
				rel: OpdsLinkRel::Start,
				href: catalog_url(&ctx, &req, "catalog"),
			},
		]),
		entries,
	);

	Ok(Xml(feed.build()?))
}

async fn get_library_by_id(
	State(ctx): State<AppState>,
	Path(OPDSURLParams {
		params: OPDSIDURLParams { id },
		..
	}): Path<OPDSURLParams<OPDSIDURLParams>>,
	pagination: Query<OffsetPagination>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Xml> {
	let user = req.user();

	// Note: This is just to enforce access to the library, otherwise we would get an
	// empty result set without informing the requester that the resource they are
	// requesting "does not exist"
	let library = library::Entity::find_for_user(&user)
		.select_only()
		.columns(library::LibraryIdentSelect::columns())
		.filter(library::Column::Id.eq(id.clone()))
		.into_model::<library::LibraryIdentSelect>()
		.one(ctx.conn.as_ref())
		.await?
		.ok_or(APIError::NotFound("Library not found".to_string()))?;

	let first_page = pagination.offset() == 0;
	let series = series::Entity::find_for_user(&user)
		.filter(series::Column::LibraryId.eq(library.id.clone()))
		.order_by_asc(series::Column::Name)
		.offset(pagination.offset().saturating_sub(1))
		.limit(pagination.limit().saturating_sub(u64::from(first_page)))
		.all(ctx.conn.as_ref())
		.await?;
	let count = series::Entity::find_for_user(&user)
		.filter(series::Column::LibraryId.eq(library.id.clone()))
		.count(ctx.conn.as_ref())
		.await?;

	let mut entries = futures_util::future::join_all(series.into_iter().map(|s| {
		OPDSEntryBuilder::<series::Model>::new(s, req.api_key())
			.with_base_path(&ctx.config.base_path)
			.into_opds_entry()
	}))
	.await;
	if first_page {
		entries.insert(
			0,
			OpdsEntry::new(
				format!("library:{}:books", library.id),
				Utc::now().into(),
				"All books".into(),
				None,
				None,
				None,
				Some(vec![OpdsLink {
					link_type: OpdsLinkType::Acquisition,
					rel: OpdsLinkRel::Subsection,
					href: catalog_url(
						&ctx,
						&req,
						&format!("libraries/{}/books", library.id),
					),
				}]),
				None,
			),
		);
	}

	let feed = OPDSFeedBuilder::new(req.api_key())
		.with_base_path(&ctx.config.base_path)
		.paginated(OPDSFeedBuilderParams {
			id,
			title: library.name.clone(),
			entries,
			href_postfix: format!("libraries/{}", library.id),
			page_params: Some(OPDSFeedBuilderPageParams {
				page: pagination.page,
				page_size: pagination.limit(),
				zero_based: pagination.zero_based.unwrap_or(false),
				count: count + 1,
			}),
			search: None,
		})?;

	Ok(Xml(feed.build()?))
}

async fn get_library_books(
	State(ctx): State<AppState>,
	Path(OPDSURLParams {
		params: OPDSIDURLParams { id },
		..
	}): Path<OPDSURLParams<OPDSIDURLParams>>,
	Query(pagination): Query<OffsetPagination>,
	Query(OPDSSearchQuery { search }): Query<OPDSSearchQuery>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Xml> {
	library::Entity::find_for_user(&req.user())
		.filter(library::Column::Id.eq(&id))
		.one(ctx.conn.as_ref())
		.await?
		.ok_or(APIError::NotFound("Library not found".into()))?;
	generate_books_feed(&ctx, &req, pagination, search, Some(id)).await
}

// FIXME: Based on testing with Panels, it seems like pagination isn't an expected default when
// a search is present? This feels both odd but understandable to support an "at a glance" view,
// but I feel like it should still support pagination...

/// A handler for GET /opds/v1.2/series, accepts a `page` URL param. Note: OPDS
/// pagination is zero-indexed.
async fn get_series(
	State(ctx): State<AppState>,
	Query(pagination): Query<OffsetPagination>,
	Query(OPDSSearchQuery { search }): Query<OPDSSearchQuery>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Xml> {
	let user = req.user();
	let search_cpy = search.clone();
	let series = series::Entity::find_for_user(&user)
		.apply_if(search_cpy, |query, search| {
			query.left_join(series_metadata::Entity).filter(
				series::Column::Name
					.contains(search.clone())
					.or(series_metadata::Column::Title.contains(search)),
			)
		})
		.order_by_asc(series::Column::Name)
		.offset(pagination.offset())
		.limit(pagination.limit())
		.all(ctx.conn.as_ref())
		.await?;
	let search_cpy = search.clone();
	let count = series::Entity::find_for_user(&user)
		.apply_if(search_cpy, |query, search| {
			query.left_join(series_metadata::Entity).filter(
				series::Column::Name
					.contains(search.clone())
					.or(series_metadata::Column::Title.contains(search)),
			)
		})
		.count(ctx.conn.as_ref())
		.await?;

	let entries = futures_util::future::join_all(series.into_iter().map(|s| {
		OPDSEntryBuilder::<series::Model>::new(s, req.api_key())
			.with_base_path(&ctx.config.base_path)
			.into_opds_entry()
	}))
	.await;

	let feed = OPDSFeedBuilder::new(req.api_key())
		.with_base_path(&ctx.config.base_path)
		.paginated(OPDSFeedBuilderParams {
			id: "allSeries".to_string(),
			title: i18n::translate!(&req, "opds.allSeriesFeed").to_string(),
			entries,
			href_postfix: "series".to_string(),
			page_params: Some(OPDSFeedBuilderPageParams {
				page: pagination.page,
				page_size: pagination.limit(),
				zero_based: pagination.zero_based.unwrap_or(false),
				count,
			}),
			search,
		})?;

	Ok(Xml(feed.build()?))
}

async fn get_latest_series(
	State(ctx): State<AppState>,
	pagination: Query<OffsetPagination>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Xml> {
	let user = req.user();
	let series = series::Entity::find_for_user(&user)
		.order_by_desc(series::Column::UpdatedAt)
		.offset(pagination.offset())
		.limit(pagination.limit())
		.all(ctx.conn.as_ref())
		.await?;
	let count = series::Entity::find_for_user(&user)
		.count(ctx.conn.as_ref())
		.await?;

	let entries = futures_util::future::join_all(series.into_iter().map(|s| {
		OPDSEntryBuilder::<series::Model>::new(s, req.api_key())
			.with_base_path(&ctx.config.base_path)
			.into_opds_entry()
	}))
	.await;

	let feed = OPDSFeedBuilder::new(req.api_key())
		.with_base_path(&ctx.config.base_path)
		.paginated(OPDSFeedBuilderParams {
			id: "latestSeries".to_string(),
			title: i18n::translate!(&req, "opds.latestSeriesFeed").to_string(),
			entries,
			href_postfix: "series/latest".to_string(),
			page_params: Some(OPDSFeedBuilderPageParams {
				page: pagination.page,
				page_size: pagination.limit(),
				zero_based: pagination.zero_based.unwrap_or(false),
				count,
			}),
			search: None,
		})?;

	Ok(Xml(feed.build()?))
}

async fn get_series_by_id(
	Path(OPDSURLParams {
		params: OPDSIDURLParams { id },
		..
	}): Path<OPDSURLParams<OPDSIDURLParams>>,
	State(ctx): State<AppState>,
	pagination: Query<OffsetPagination>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Xml> {
	let user = req.user();
	let series::ModelWithMetadata { series, metadata } =
		series::ModelWithMetadata::find_for_user(&user)
			.filter(series::Column::Id.eq(id.clone()))
			.into_model::<series::ModelWithMetadata>()
			.one(ctx.conn.as_ref())
			.await?
			.ok_or(APIError::NotFound(format!("Series {id} not found")))?;

	let books = media::Entity::order_in_series(
		OPDSPublicationEntity::find_for_user(&user)
			.filter(media::Column::SeriesId.eq(id.clone())),
	)
	.offset(pagination.offset())
	.limit(pagination.limit())
	.into_model::<OPDSPublicationEntity>()
	.all(ctx.conn.as_ref())
	.await?;
	let count = OPDSPublicationEntity::find_for_user(&user)
		.filter(media::Column::SeriesId.eq(id.clone()))
		.count(ctx.conn.as_ref())
		.await?;

	let entries = futures_util::future::join_all(books.into_iter().map(|m| {
		OPDSEntryBuilder::<OPDSPublicationEntity>::new(m, req.api_key())
			.with_base_path(&ctx.config.base_path)
			.into_opds_entry()
	}))
	.await;

	let title = metadata
		.and_then(|m| m.title.clone())
		.unwrap_or_else(|| series.name.clone());

	let feed = OPDSFeedBuilder::new(req.api_key())
		.with_base_path(&ctx.config.base_path)
		.paginated(OPDSFeedBuilderParams {
			id: series.id.clone(),
			title,
			entries,
			href_postfix: format!("series/{}", series.id),
			page_params: Some(OPDSFeedBuilderPageParams {
				page: pagination.page,
				page_size: pagination.limit(),
				zero_based: pagination.zero_based.unwrap_or(false),
				count,
			}),
			search: None,
		})?;

	Ok(Xml(feed.build()?))
}

/// A handler for GET /opds/v1.2/search/feed, unified search returning libraries + series + books
async fn search_feed(
	State(ctx): State<AppState>,
	Query(OPDSSearchQuery { search }): Query<OPDSSearchQuery>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Xml> {
	let search = search.unwrap_or_default();
	if search.is_empty() {
		let feed = OpdsFeed::new(
			"searchFeed".to_string(),
			i18n::translate!(&req, "opds.searchResults").to_string(),
			Some(vec![
				OpdsLink {
					link_type: OpdsLinkType::Navigation,
					rel: OpdsLinkRel::ItSelf,
					href: catalog_url(&ctx, &req, "search/feed"),
				},
				OpdsLink {
					link_type: OpdsLinkType::Navigation,
					rel: OpdsLinkRel::Start,
					href: catalog_url(&ctx, &req, "catalog"),
				},
			]),
			vec![],
		);
		return Ok(Xml(feed.build()?));
	}

	let user = req.user();
	let mut entries = Vec::new();

	// Search libraries
	let libraries = library::Entity::find_for_user(&user)
		.filter(library::Column::Name.contains(&search))
		.order_by_asc(library::Column::Name)
		.all(ctx.conn.as_ref())
		.await?;
	for lib in libraries {
		entries.push(
			OPDSEntryBuilder::<library::Model>::new(lib, req.api_key())
				.with_base_path(&ctx.config.base_path)
				.into_opds_entry()
				.await,
		);
	}

	// Search series
	let series = series::Entity::find_for_user(&user)
		.left_join(series_metadata::Entity)
		.filter(
			series::Column::Name
				.contains(&search)
				.or(series_metadata::Column::Title.contains(&search)),
		)
		.order_by_asc(series::Column::Name)
		.all(ctx.conn.as_ref())
		.await?;
	for s in series {
		entries.push(
			OPDSEntryBuilder::<series::Model>::new(s, req.api_key())
				.with_base_path(&ctx.config.base_path)
				.into_opds_entry()
				.await,
		);
	}

	// Search books by name, metadata title, summary, and writers
	let books = OPDSPublicationEntity::find_for_user(&user)
		.filter(
			media::Column::Name
				.contains(&search)
				.or(media_metadata::Column::Title.contains(&search))
				.or(media_metadata::Column::Summary.contains(&search))
				.or(media_metadata::Column::Writers.contains(&search)),
		)
		.order_by_asc(media::Column::Name)
		.into_model::<OPDSPublicationEntity>()
		.all(ctx.conn.as_ref())
		.await?;
	for book in books {
		entries.push(
			OPDSEntryBuilder::<OPDSPublicationEntity>::new(book, req.api_key())
				.with_base_path(&ctx.config.base_path)
				.into_opds_entry()
				.await,
		);
	}

	let feed = OpdsFeed::new(
		"searchFeed".to_string(),
		i18n::translate!(&req, "opds.searchResults").to_string(),
		Some(vec![
			OpdsLink {
				link_type: OpdsLinkType::Navigation,
				rel: OpdsLinkRel::ItSelf,
				href: catalog_url(&ctx, &req, &format!("search/feed?search={}", search)),
			},
			OpdsLink {
				link_type: OpdsLinkType::Navigation,
				rel: OpdsLinkRel::Start,
				href: catalog_url(&ctx, &req, "catalog"),
			},
		]),
		entries,
	);

	Ok(Xml(feed.build()?))
}

/// A handler for GET /opds/v1.2/books, paginated book listing with optional search
async fn get_books(
	State(ctx): State<AppState>,
	Query(pagination): Query<OffsetPagination>,
	Query(OPDSSearchQuery { search }): Query<OPDSSearchQuery>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Xml> {
	generate_books_feed(&ctx, &req, pagination, search, None).await
}

async fn generate_books_feed(
	ctx: &AppState,
	req: &AuthContext,
	pagination: OffsetPagination,
	search: Option<String>,
	library_id: Option<String>,
) -> APIResult<Xml> {
	let user = req.user();
	let query = OPDSPublicationEntity::find_for_user(&user)
		.apply_if(library_id.clone(), |query, id| {
			query.filter(media::Column::LibraryId.eq(id))
		})
		.apply_if(search.clone(), |query, search| {
			query.filter(
				media::Column::Name
					.contains(search.clone())
					.or(media_metadata::Column::Title.contains(search.clone()))
					.or(media_metadata::Column::Summary.contains(search.clone()))
					.or(media_metadata::Column::Writers.contains(search)),
			)
		});
	let count = query.clone().count(ctx.conn.as_ref()).await?;
	let books = query
		.order_by_asc(media::Column::Name)
		.offset(pagination.offset())
		.limit(pagination.limit())
		.into_model::<OPDSPublicationEntity>()
		.all(ctx.conn.as_ref())
		.await?;

	let entries = futures_util::future::join_all(books.into_iter().map(|m| {
		OPDSEntryBuilder::<OPDSPublicationEntity>::new(m, req.api_key())
			.with_base_path(&ctx.config.base_path)
			.into_opds_entry()
	}))
	.await;

	let feed = OPDSFeedBuilder::new(req.api_key())
		.with_base_path(&ctx.config.base_path)
		.paginated(OPDSFeedBuilderParams {
			id: library_id
				.as_ref()
				.map(|id| format!("library:{id}:books"))
				.unwrap_or_else(|| "allBooks".into()),
			title: i18n::translate!(&req, "opds.allBooksFeed").to_string(),
			entries,
			href_postfix: library_id
				.map(|id| format!("libraries/{id}/books"))
				.unwrap_or_else(|| "books".into()),
			page_params: Some(OPDSFeedBuilderPageParams {
				page: pagination.page,
				page_size: pagination.limit(),
				zero_based: pagination.zero_based.unwrap_or(false),
				count,
			}),
			search,
		})?;

	Ok(Xml(feed.build()?))
}

/// A handler for GET /opds/v1.2/books/latest, latest books ordered by created_at DESC
async fn get_latest_books(
	State(ctx): State<AppState>,
	pagination: Query<OffsetPagination>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Xml> {
	let user = req.user();

	let books = OPDSPublicationEntity::find_for_user(&user)
		.order_by_desc(media::Column::CreatedAt)
		.offset(pagination.offset())
		.limit(pagination.limit())
		.into_model::<OPDSPublicationEntity>()
		.all(ctx.conn.as_ref())
		.await?;

	let count = OPDSPublicationEntity::find_for_user(&user)
		.count(ctx.conn.as_ref())
		.await?;

	let entries = futures_util::future::join_all(books.into_iter().map(|m| {
		OPDSEntryBuilder::<OPDSPublicationEntity>::new(m, req.api_key())
			.with_base_path(&ctx.config.base_path)
			.into_opds_entry()
	}))
	.await;

	let feed = OPDSFeedBuilder::new(req.api_key())
		.with_base_path(&ctx.config.base_path)
		.paginated(OPDSFeedBuilderParams {
			id: "latestBooks".to_string(),
			title: i18n::translate!(&req, "opds.latestBooksFeed").to_string(),
			entries,
			href_postfix: "books/latest".to_string(),
			page_params: Some(OPDSFeedBuilderPageParams {
				page: pagination.page,
				page_size: pagination.limit(),
				zero_based: pagination.zero_based.unwrap_or(false),
				count,
			}),
			search: None,
		})?;

	Ok(Xml(feed.build()?))
}

// TODO: support something like `STRICT_OPDS` to enforce OPDS compliance conditionally
fn handle_opds_image_response(
	content_type: ContentType,
	image_buffer: Vec<u8>,
) -> APIResult<ImageResponse> {
	if content_type.is_opds_legacy_image() {
		Ok(ImageResponse::new(content_type, image_buffer))
	} else if content_type.is_decodable_image() {
		tracing::debug!("Converting image to JPEG for legacy OPDS compatibility");
		let jpeg_buffer = tokio::task::block_in_place(|| {
			let converted = GenericImageProcessor::generate(
				&image_buffer,
				ImageProcessorOptions {
					format: SupportedImageFormat::Jpeg,
					..Default::default()
				},
			)?;
			Ok::<Vec<u8>, APIError>(converted)
		})?;
		Ok(ImageResponse::new(ContentType::JPEG, jpeg_buffer))
	} else {
		tracing::warn!(
			?content_type,
			"Encountered image which does not conform to legacy OPDS image requirements"
		);
		Ok(ImageResponse::new(content_type, image_buffer))
	}
}

/// A handler for GET /opds/v1.2/books/{id}/thumbnail, returns the thumbnail
async fn get_book_thumbnail(
	Path(OPDSURLParams {
		params: OPDSIDURLParams { id },
		..
	}): Path<OPDSURLParams<OPDSIDURLParams>>,
	State(ctx): State<AppState>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<ImageResponse> {
	let user = req.user();
	let book = media::Entity::find_for_user(&user)
		.columns(vec![media::Column::Id, media::Column::Path])
		.filter(media::Column::Id.eq(id))
		.into_model::<media::MediaIdentSelect>()
		.one(ctx.conn.as_ref())
		.await?
		.ok_or(APIError::NotFound("Book not found".to_string()))?;

	let adjusted_config = StumpConfig {
		pdf_prerender_range: 0, // Disable PDF prerendering for thumbnails since we only need the first page
		..ctx.config.as_ref().clone()
	};

	let (content_type, image_buffer) =
		extract_cover(PathBuf::from(book.path), &adjusted_config)
			.await?
			.ok_or_else(|| APIError::NotFound("No cover available".to_string()))?;

	handle_opds_image_response(content_type, image_buffer)
}

/// A handler for GET /opds/v1.2/books/{id}/page/{page}, returns the page
///
/// Note: Reading progression tracking can be disabled via the ENABLE_OPDS_PROGRESSION
/// configuration variable to avoid inaccurate tracking when clients preload pages.
#[tracing::instrument(skip(ctx, req), fields(book_id = %id, page, zero_based = ?pagination.zero_based))]
async fn get_book_page(
	Path(OPDSURLParams {
		params: OPDSPageURLParams { id, page },
		..
	}): Path<OPDSURLParams<OPDSPageURLParams>>,
	State(ctx): State<AppState>,
	pagination: Query<OffsetPagination>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<ImageResponse> {
	// OPDS defaults to zero-indexed pages, I don't even think it allows the
	// zero_based query param to be set.
	let zero_based = pagination.zero_based.unwrap_or(true);
	let mut correct_page = page;
	if zero_based {
		correct_page = page + 1;
	}

	let user = req.user();
	let book = media::Entity::find_for_user(&user)
		.filter(media::Column::Id.eq(id.clone()))
		.one(ctx.conn.as_ref())
		.await?
		.ok_or(APIError::NotFound("Book not found".to_string()))?;

	if ctx.config.enable_opds_progression {
		let percentage = compute_page_based_percentage(correct_page, book.pages);
		let progression = NormalizedProgression {
			page: Some(correct_page),
			percentage: Some(percentage),
			did_complete: book.pages == correct_page,
			..Default::default()
		};

		let reading_session =
			upsert_reading_session(ctx.conn.as_ref(), &user, &id, progression).await?;
		tracing::trace!(?reading_session, "Upserted active reading session");
	}

	let (content_type, image_buffer) =
		get_page(PathBuf::from(book.path), correct_page, &ctx.config).await?;

	handle_opds_image_response(content_type, image_buffer)
}

/// A handler for GET /opds/v1.2/books/{id}/file/{filename}, returns the book
async fn download_book(
	Path(OPDSURLParams {
		params: OPDSFilenameURLParams { id, .. },
		..
	}): Path<OPDSURLParams<OPDSFilenameURLParams>>,
	State(ctx): State<AppState>,
	Extension(req): Extension<AuthContext>,
	headers: HeaderMap,
) -> APIResult<impl IntoResponse> {
	serve_media::serve_media_file(req, headers, ctx.conn.as_ref(), id).await
}
