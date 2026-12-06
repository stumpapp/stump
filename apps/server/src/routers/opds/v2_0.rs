use std::path::PathBuf;

use axum::{
	Extension, Json, Router,
	extract::{Path, Query, State},
	http::{HeaderMap, HeaderValue, header},
	middleware,
	response::IntoResponse,
	routing::get,
};
use graphql::{data::AuthContext, pagination::OffsetPagination};
use models::{
	domain::reading_progress::compute_page_based_percentage,
	services::reading_progress::{NormalizedProgression, upsert_reading_session},
};
use models::{
	entity::{
		library, media, media_metadata, reading_device, reading_session, series,
		series_metadata, user::AuthUser,
	},
	shared::enums::ReadingStatus,
};
use sea_orm::{
	ActiveValue::Set, Condition, ExprTrait, Order, QueryOrder, QueryTrait,
	TransactionTrait, prelude::*, sea_query::Expr,
};
use sea_orm::{PaginatorTrait, QuerySelect};
use serde::{Deserialize, Serialize};
use stump_core::{
	Ctx,
	media::processor::get_page,
	opds::v2_0::{
		authentication::{
			OPDS_AUTHENTICATION_DOCUMENT_TYPE, OPDSAuthenticationDocument,
			OPDSAuthenticationDocumentBuilder, OPDSSupportedAuthFlow,
		},
		entity::{OPDSProgressionEntity, OPDSPublicationEntity},
		feed::{OPDSFeed, OPDSFeedBuilder},
		group::OPDSFeedGroupBuilder,
		link::{
			OPDSBaseLinkBuilder, OPDSLink, OPDSLinkFinalizer, OPDSLinkRel, OPDSLinkType,
			OPDSNavigationLink, OPDSNavigationLinkBuilder,
		},
		metadata::{OPDSMetadata, OPDSMetadataBuilder, OPDSPaginationMetadataBuilder},
		progression::OPDSProgression,
		publication::OPDSPublication,
	},
	utils::chain_optional_iter,
};

use crate::{
	config::state::AppState,
	errors::{APIError, APIResult},
	middleware::{auth::auth_middleware, host::HostExtractor},
	routers::{api::v2::media::get_media_thumbnail_by_id, relative_favicon_path},
	utils::{http::ImageResponse, serve_media},
};

const DEFAULT_LIMIT: u64 = 10;

pub(crate) fn mount(app_state: AppState) -> Router<AppState> {
	Router::new()
		.nest(
			"/v2.0",
			Router::new()
				.route("/auth", get(auth))
				.route("/catalog", get(catalog))
				.route("/search", get(search))
				.nest(
					"/libraries",
					Router::new().route("/", get(browse_libraries)).nest(
						"/{id}",
						Router::new()
							.route("/", get(browse_library_by_id))
							.nest(
								"/books",
								Router::new()
									.route("/", get(browse_library_books))
									.route("/latest", get(latest_library_books)),
							)
							.route("/series", get(browse_library_series)),
					),
				)
				.nest(
					"/series",
					Router::new().route("/", get(browse_series)).nest(
						"/{id}",
						Router::new().route("/", get(browse_series_by_id)),
					),
				)
				.nest(
					"/books",
					Router::new()
						.route("/browse", get(browse_books))
						.route("/latest", get(latest_books))
						.route("/keep-reading", get(keep_reading))
						.nest(
							"/{id}",
							Router::new()
								.route("/", get(get_book_by_id))
								.route("/thumbnail", get(get_book_thumbnail))
								.route("/pages/{page}", get(get_book_page))
								.route(
									"/progression",
									get(get_book_progression)
										.put(update_book_progression),
								)
								.route("/file", get(download_book)),
						),
				),
		)
		.layer(middleware::from_fn_with_state(app_state, auth_middleware))
}

/// A wrapper struct for an OPDS authentication document, which is used to set the
/// appropriate content type header. The Json extractor would otherwise set it incorrectly
struct OPDSAuthDocWrapper(OPDSAuthenticationDocument);

impl IntoResponse for OPDSAuthDocWrapper {
	fn into_response(self) -> axum::http::Response<axum::body::Body> {
		let mut base_resp = Json(self.0).into_response();
		let Ok(header_value) = HeaderValue::from_str(OPDS_AUTHENTICATION_DOCUMENT_TYPE)
		else {
			tracing::error!(
				"Failed to convert OPDS_AUTHENTICATION_DOCUMENT_TYPE to HeaderValue"
			);
			return base_resp;
		};
		base_resp
			.headers_mut()
			.insert(header::CONTENT_TYPE, header_value);
		base_resp
	}
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct OPDSSearchQuery {
	#[serde(default)]
	query: Option<String>,
}

/// The filter options for browsing books, based on the OPDS/Readium spec
///
/// See https://readium.org/webpub-manifest/schema/metadata.schema.json
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OPDSBrowseFilter {
	author: Option<String>, // Note: Filter by writers
	penciler: Option<String>,
	colorist: Option<String>,
	inker: Option<String>,
	letterer: Option<String>,
	editor: Option<String>,
	cover_artist: Option<String>,
	subject: Option<String>,
	characters: Option<String>,
	teams: Option<String>,
}

impl OPDSBrowseFilter {
	/// Transform self into a valid SeaORM [Condition] to apply as a filter
	fn into_condition(self) -> Option<Condition> {
		let mut condition = Condition::all();
		let mut has_filter = false;

		let field_mappings: Vec<(Option<String>, media_metadata::Column)> = vec![
			(self.author, media_metadata::Column::Writers),
			(self.penciler, media_metadata::Column::Pencillers),
			(self.colorist, media_metadata::Column::Colorists),
			(self.inker, media_metadata::Column::Inkers),
			(self.letterer, media_metadata::Column::Letterers),
			(self.editor, media_metadata::Column::Editors),
			(self.cover_artist, media_metadata::Column::CoverArtists),
			(self.subject, media_metadata::Column::Genres),
			(self.characters, media_metadata::Column::Characters),
			(self.teams, media_metadata::Column::Teams),
		];

		for (value, column) in field_mappings {
			if let Some(val) = value {
				condition = condition.add(column.like(format!("%{val}%")));
				has_filter = true;
			}
		}

		if has_filter { Some(condition) } else { None }
	}

	/// Generate a query string from the filter, used for the browse links
	fn to_query_string(&self) -> String {
		let mut parts = Vec::new();

		let fields: Vec<(&str, &Option<String>)> = vec![
			("author", &self.author),
			("penciler", &self.penciler),
			("colorist", &self.colorist),
			("inker", &self.inker),
			("letterer", &self.letterer),
			("editor", &self.editor),
			("coverArtist", &self.cover_artist),
			("subject", &self.subject),
			("characters", &self.characters),
			("teams", &self.teams),
		];

		for (key, value) in fields {
			if let Some(val) = value {
				parts.push(format!("{}={}", key, urlencoding::encode(val)));
			}
		}

		parts.join("&")
	}

	// TODO: There is an argument to have localization for the OPDS

	/// Generate a basic human-readable subtitle describing the active filters, basically
	/// just lists them out
	fn subtitle(&self) -> Option<String> {
		let parts: Vec<String> = [
			self.author.as_ref().map(|v| format!("author {v}")),
			self.penciler.as_ref().map(|v| format!("penciler {v}")),
			self.colorist.as_ref().map(|v| format!("colorist {v}")),
			self.inker.as_ref().map(|v| format!("inker {v}")),
			self.letterer.as_ref().map(|v| format!("letterer {v}")),
			self.editor.as_ref().map(|v| format!("editor {v}")),
			self.cover_artist
				.as_ref()
				.map(|v| format!("cover artist {v}")),
			self.subject.as_ref().map(|v| format!("subject {v}")),
			self.characters.as_ref().map(|v| format!("characters {v}")),
			self.teams.as_ref().map(|v| format!("teams {v}")),
		]
		.into_iter()
		.flatten()
		.collect();

		if parts.is_empty() {
			return None;
		}

		let list = match parts.len() {
			1 => parts[0].clone(),
			2 => format!("{} and {}", parts[0], parts[1]),
			_ => {
				let (last, rest) = parts.split_last().unwrap();
				format!("{}, and {last}", rest.join(", "))
			},
		};

		Some(format!("Filtered by {list}"))
	}
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OPDSBrowseParams {
	#[serde(flatten)]
	pagination: OffsetPagination,
	#[serde(flatten)]
	filter: OPDSBrowseFilter,
}

fn pagination_href(base_url: &str, pagination: &OffsetPagination, page: u64) -> String {
	let separator = if base_url.contains('?') { "&" } else { "?" };
	let mut href = format!("{base_url}{separator}page={page}");

	if pagination.page_size != Some(20) {
		href.push_str(&format!("&page_size={}", pagination.limit()));
	}
	if pagination.zero_based == Some(true) {
		href.push_str("&zero_based=true");
	}

	href
}

#[tracing::instrument]
async fn auth(HostExtractor(host): HostExtractor) -> APIResult<OPDSAuthDocWrapper> {
	Ok(OPDSAuthDocWrapper(
		OPDSAuthenticationDocumentBuilder::default()
			.id(host.url_for_path("/opds/v2.0/auth"))
			.description(OPDSSupportedAuthFlow::Basic.description().to_string())
			.links(vec![
				OPDSLink::help(),
				OPDSLink::logo(format!("{}{}", host.url(), relative_favicon_path())),
			])
			.build()?,
	))
}

#[tracing::instrument(err, skip(ctx))]
async fn catalog(
	State(ctx): State<AppState>,
	HostExtractor(host): HostExtractor,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Json<OPDSFeed>> {
	let user = req.user();
	let link_finalizer = OPDSLinkFinalizer::from(host);

	let libraries = library::Entity::find_for_user(&user)
		.limit(DEFAULT_LIMIT)
		.all(ctx.conn.as_ref())
		.await?;
	let library_count = library::Entity::find_for_user(&user)
		.count(ctx.conn.as_ref())
		.await?;
	let library_group = OPDSFeedGroupBuilder::default()
		.metadata(
			OPDSMetadataBuilder::default()
				.title(i18n::translate!(&req, "opds.libraries").to_string())
				.pagination(Some(
					OPDSPaginationMetadataBuilder::default()
						.number_of_items(library_count)
						.items_per_page(DEFAULT_LIMIT)
						.current_page(1)
						.build()?,
				))
				.build()?,
		)
		.links(link_finalizer.finalize_all(vec![OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href("/opds/v2.0/libraries".to_string())
					.rel(OPDSLinkRel::SelfLink.item())
					.build()?,
			)]))
		.navigation(
			libraries
				.into_iter()
				.map(OPDSNavigationLink::from)
				.map(|link| link.finalize(&link_finalizer))
				.collect::<Vec<OPDSNavigationLink>>(),
		)
		.build()?;

	let latest_books = OPDSPublicationEntity::find_for_user(&user)
		.limit(DEFAULT_LIMIT)
		.order_by_desc(media::Column::CreatedAt)
		.into_model::<OPDSPublicationEntity>()
		.all(ctx.conn.as_ref())
		.await?;
	let latest_books_count = media::Entity::find_for_user(&user)
		.count(ctx.conn.as_ref())
		.await?;
	let publications = OPDSPublication::vec_from_books(
		ctx.conn.as_ref(),
		link_finalizer.clone(),
		latest_books,
	)
	.await?;
	let latest_books_group = OPDSFeedGroupBuilder::default()
		.metadata(
			OPDSMetadataBuilder::default()
				.title(i18n::translate!(&req, "opds.latestBooksFeed").to_string())
				.pagination(Some(
					OPDSPaginationMetadataBuilder::default()
						.number_of_items(latest_books_count)
						.items_per_page(DEFAULT_LIMIT)
						.current_page(1)
						.build()?,
				))
				.build()?,
		)
		.links(link_finalizer.finalize_all(vec![OPDSLink::Link(
			OPDSBaseLinkBuilder::default()
				.href("/opds/v2.0/books/latest".to_string())
				.rel(OPDSLinkRel::SelfLink.item())
				.build()?,
		)]))
		.publications(publications)
		.build()?;

	let in_progress_filter = Condition::all()
		.add(reading_session::Column::UserId.eq(user.id.clone()))
		.add(reading_session::Column::Status.eq(ReadingStatus::Reading));
	let continue_reading = OPDSPublicationEntity::find_for_user(&user)
		.filter(in_progress_filter.clone())
		.limit(DEFAULT_LIMIT)
		.order_by_desc(reading_session::Column::UpdatedAt)
		.into_model::<OPDSPublicationEntity>()
		.all(ctx.conn.as_ref())
		.await?;
	let continue_reading_count = OPDSPublicationEntity::find_for_user(&user)
		.filter(in_progress_filter)
		.count(ctx.conn.as_ref())
		.await?;

	let publications = OPDSPublication::vec_from_books(
		ctx.conn.as_ref(),
		link_finalizer.clone(),
		continue_reading,
	)
	.await?;
	let keep_reading_group = OPDSFeedGroupBuilder::default()
		.metadata(
			OPDSMetadataBuilder::default()
				.title(i18n::translate!(&req, "opds.keepReadingFeed").to_string())
				.pagination(Some(
					OPDSPaginationMetadataBuilder::default()
						.number_of_items(continue_reading_count)
						.items_per_page(DEFAULT_LIMIT)
						.current_page(1)
						.build()?,
				))
				.build()?,
		)
		.links(link_finalizer.finalize_all(vec![OPDSLink::Link(
			OPDSBaseLinkBuilder::default()
				.href("/opds/v2.0/books/keep-reading".to_string())
				.rel(OPDSLinkRel::SelfLink.item())
				.build()?,
		)]))
		.publications(publications)
		.build()?;

	Ok(Json(
		OPDSFeedBuilder::default()
			.metadata(
				OPDSMetadataBuilder::default()
					.title(i18n::translate!(&req, "opds.catalogV2").to_string())
					.modified(OPDSMetadata::generate_modified())
					.build()?,
			)
			.links(link_finalizer.finalize_all(vec![
				OPDSBaseLinkBuilder::default()
					.href("/opds/v2.0/catalog".to_string())
					.rel(OPDSLinkRel::SelfLink.item())
					.build()?.as_link(),
				OPDSBaseLinkBuilder::default()
					.href("/opds/v2.0/catalog".to_string())
					.rel(OPDSLinkRel::Start.item())
					.build()?.as_link(),
				OPDSBaseLinkBuilder::default()
					.href("/opds/v2.0/search{?query}".to_string())
					.rel(OPDSLinkRel::Search.item())
					._type(OPDSLinkType::OpdsJson)
					.templated(true)
					.build()?.as_link(),
			]))
			.navigation(vec![
				OPDSNavigationLinkBuilder::default()
					.title(i18n::translate!(&req, "opds.libraries").to_string())
					.base_link(
						OPDSBaseLinkBuilder::default()
							.href(link_finalizer.format_link("/opds/v2.0/libraries"))
							.rel(OPDSLinkRel::Subsection.item())
							.build()?,
					)
					.build()?,
			])
			.groups(vec![library_group, latest_books_group, keep_reading_group])
			.build()?,
	))
}

#[tracing::instrument(err, skip(ctx))]
async fn search(
	State(ctx): State<AppState>,
	HostExtractor(host): HostExtractor,
	Query(OPDSSearchQuery { query }): Query<OPDSSearchQuery>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Json<OPDSFeed>> {
	let user = req.user();
	let link_finalizer = OPDSLinkFinalizer::from(host);
	let query = query.ok_or(APIError::BadRequest(
		"Query parameter is required".to_string(),
	))?;

	let libraries = library::Entity::find_for_user(&user)
		.filter(library::Column::Name.contains(query.clone()))
		.limit(DEFAULT_LIMIT)
		.all(ctx.conn.as_ref())
		.await?;
	let library_count = library::Entity::find_for_user(&user)
		.filter(library::Column::Name.contains(query.clone()))
		.count(ctx.conn.as_ref())
		.await?;

	let library_group = OPDSFeedGroupBuilder::default()
		.metadata(
			OPDSMetadataBuilder::default()
				.title(i18n::translate!(&req, "opds.libraries").to_string())
				.pagination(Some(
					OPDSPaginationMetadataBuilder::default()
						.number_of_items(library_count)
						.items_per_page(DEFAULT_LIMIT)
						.current_page(1)
						.build()?,
				))
				.build()?,
		)
		.links(link_finalizer.finalize_all(vec![OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href(format!("/opds/v2.0/libraries/search?query={}", query.clone()))
					.rel(OPDSLinkRel::SelfLink.item())
					.build()?,
			)]))
		.navigation(
			libraries
				.into_iter()
				.map(OPDSNavigationLink::from)
				.map(|link| link.finalize(&link_finalizer))
				.collect::<Vec<OPDSNavigationLink>>(),
		)
		.build()?;

	let series_condition = Condition::any()
		.add(series::Column::Name.contains(query.clone()))
		.add(series_metadata::Column::Title.contains(query.clone()));
	let series = series::Entity::find_for_user(&user)
		.left_join(series_metadata::Entity)
		.filter(series_condition.clone())
		.limit(DEFAULT_LIMIT)
		.all(ctx.conn.as_ref())
		.await?;
	let series_count = series::Entity::find_for_user(&user)
		.left_join(series_metadata::Entity)
		.filter(series_condition)
		.count(ctx.conn.as_ref())
		.await?;

	let series_group = OPDSFeedGroupBuilder::default()
		.metadata(
			OPDSMetadataBuilder::default()
				.title(i18n::translate!(&req, "opds.series").to_string())
				.pagination(Some(
					OPDSPaginationMetadataBuilder::default()
						.number_of_items(series_count)
						.items_per_page(DEFAULT_LIMIT)
						.current_page(1)
						.build()?,
				))
				.build()?,
		)
		.links(link_finalizer.finalize_all(vec![OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href(format!("/opds/v2.0/series/search?query={}", query.clone()))
					.rel(OPDSLinkRel::SelfLink.item())
					.build()?,
			)]))
		.navigation(
			series
				.into_iter()
				.map(OPDSNavigationLink::from)
				.map(|link| link.finalize(&link_finalizer))
				.collect::<Vec<OPDSNavigationLink>>(),
		)
		.build()?;

	let book_condition = Condition::any()
		.add(media::Column::Name.contains(query.clone()))
		.add(media_metadata::Column::Title.contains(query.clone()));
	let books = OPDSPublicationEntity::find_for_user(&user)
		.filter(book_condition.clone())
		.order_by_asc(media::Column::Name)
		.limit(DEFAULT_LIMIT)
		.into_model::<OPDSPublicationEntity>()
		.all(ctx.conn.as_ref())
		.await?;
	let books_count = OPDSPublicationEntity::find_for_user(&user)
		.filter(book_condition)
		.count(ctx.conn.as_ref())
		.await?;

	let publications =
		OPDSPublication::vec_from_books(ctx.conn.as_ref(), link_finalizer.clone(), books)
			.await?;
	let books_group = OPDSFeedGroupBuilder::default()
		.metadata(
			OPDSMetadataBuilder::default()
				.title(i18n::translate!(&req, "opds.books").to_string())
				.pagination(Some(
					OPDSPaginationMetadataBuilder::default()
						.number_of_items(books_count)
						.items_per_page(DEFAULT_LIMIT)
						.current_page(1)
						.build()?,
				))
				.build()?,
		)
		.links(link_finalizer.finalize_all(vec![OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href(format!("/opds/v2.0/books/search?query={}", query.clone()))
					.rel(OPDSLinkRel::SelfLink.item())
					.build()?,
			)]))
		.publications(publications)
		.build()?;

	Ok(Json(
		OPDSFeedBuilder::default()
			.metadata(
				OPDSMetadataBuilder::default()
					.title(format!(
						"{} - {}",
						i18n::translate!(&req, "opds.search"),
						query.clone()
					))
					// TODO: too tired rn but should be a template value in locale imo
					.modified(OPDSMetadata::generate_modified())
					.build()?,
			)
			.links(link_finalizer.finalize_all(vec![
					OPDSBaseLinkBuilder::default()
						.href(format!("/opds/v2.0/search?query={}", query.clone()))
						.rel(OPDSLinkRel::SelfLink.item())
						.build()?.as_link(),
					OPDSBaseLinkBuilder::default()
						.href("/opds/v2.0/catalog".to_string())
						.rel(OPDSLinkRel::Start.item())
						.build()?.as_link(),
				]))
			.groups(vec![library_group, series_group, books_group])
			.build()?,
	))
}

/// A route handler which returns a feed of libraries for a user. The feed includes groups for
/// series and books in each library.
#[tracing::instrument(skip(ctx))]
async fn browse_libraries(
	State(ctx): State<AppState>,
	HostExtractor(host): HostExtractor,
	pagination: Query<OffsetPagination>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Json<OPDSFeed>> {
	let link_finalizer = OPDSLinkFinalizer::from(host);

	let user = req.user();

	let take = pagination.limit();

	let libraries = library::Entity::find_for_user(&user)
		.limit(take)
		.offset(pagination.offset())
		.order_by_asc(library::Column::Name)
		.all(ctx.conn.as_ref())
		.await?;
	let library_count = library::Entity::find_for_user(&user)
		.count(ctx.conn.as_ref())
		.await?;

	let series = series::Entity::find_for_user(&user)
		.limit(DEFAULT_LIMIT)
		.order_by_asc(series::Column::Name)
		.all(ctx.conn.as_ref())
		.await?;
	let series_count = series::Entity::find_for_user(&user)
		.count(ctx.conn.as_ref())
		.await?;

	let series_group = OPDSFeedGroupBuilder::default()
		.metadata(
			OPDSMetadataBuilder::default()
				.title(i18n::translate!(&req, "opds.series").to_string())
				.pagination(Some(
					OPDSPaginationMetadataBuilder::default()
						.number_of_items(series_count)
						.items_per_page(DEFAULT_LIMIT)
						.current_page(1)
						.build()?,
				))
				.build()?,
		)
		.links(link_finalizer.finalize_all(vec![OPDSLink::Link(
			OPDSBaseLinkBuilder::default()
				.href("/opds/v2.0/series".to_string())
				.rel(OPDSLinkRel::SelfLink.item())
				.build()?,
		)]))
		.navigation(
			series
				.into_iter()
				.map(OPDSNavigationLink::from)
				.map(|link| link.finalize(&link_finalizer))
				.collect::<Vec<OPDSNavigationLink>>(),
		)
		.build()?;

	let previous_link = match pagination.previous_page() {
		Some(page) => Some(
			link_finalizer.finalize(OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href(pagination_href("/opds/v2.0/libraries", &pagination, page))
					.rel(OPDSLinkRel::Previous.item())
					.build()?,
			)),
		),
		None => None,
	};
	let next_link = if (pagination.offset() + take) < library_count {
		Some(
			link_finalizer.finalize(OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href(pagination_href(
						"/opds/v2.0/libraries",
						&pagination,
						pagination.next_page(),
					))
					.rel(OPDSLinkRel::Next.item())
					.build()?,
			)),
		)
	} else {
		None
	};

	Ok(Json(
		OPDSFeedBuilder::default()
			.metadata(
				OPDSMetadataBuilder::default()
					.title(i18n::translate!(&req, "opds.browseLibraries").to_string())
					.pagination(Some(
						OPDSPaginationMetadataBuilder::default()
							.number_of_items(library_count)
							.items_per_page(take)
							.current_page(pagination.page)
							.build()?,
					))
					.build()?,
			)
			.links(
				link_finalizer.finalize_all(chain_optional_iter(
					[OPDSLink::Link(
						OPDSBaseLinkBuilder::default()
							.href(pagination_href(
								"/opds/v2.0/libraries",
								&pagination,
								pagination.page,
							))
							.rel(OPDSLinkRel::SelfLink.item())
							.build()?,
					)],
					[previous_link, next_link],
				)),
			)
			.navigation(
				libraries
					.into_iter()
					.map(OPDSNavigationLink::from)
					.map(|link| link.finalize(&link_finalizer))
					.collect::<Vec<OPDSNavigationLink>>(),
			)
			.groups(vec![series_group])
			.build()?,
	))
}

#[tracing::instrument(skip(ctx))]
async fn browse_library_by_id(
	State(ctx): State<AppState>,
	HostExtractor(host): HostExtractor,
	Path(id): Path<String>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Json<OPDSFeed>> {
	let link_finalizer = OPDSLinkFinalizer::from(host);

	let user = req.user();

	let library = library::Entity::find_for_user(&user)
		.filter(library::Column::Id.eq(id.clone()))
		.one(ctx.conn.as_ref())
		.await?
		.ok_or(APIError::NotFound("Library not found".to_string()))?;

	let library_books = OPDSPublicationEntity::find_for_user(&user)
		.filter(media::Column::LibraryId.eq(id.clone()))
		.limit(DEFAULT_LIMIT)
		.order_by_asc(media::Column::Name)
		.into_model::<OPDSPublicationEntity>()
		.all(ctx.conn.as_ref())
		.await?;
	let library_books_count = OPDSPublicationEntity::find_for_user(&user)
		.filter(media::Column::LibraryId.eq(id.clone()))
		.count(ctx.conn.as_ref())
		.await?;

	let books_group = OPDSFeedGroupBuilder::default()
		.metadata(
			OPDSMetadataBuilder::default()
				.title(i18n::translate!(&req, "opds.libraryBooksAll").to_string())
				.pagination(Some(
					OPDSPaginationMetadataBuilder::default()
						.number_of_items(library_books_count)
						.items_per_page(DEFAULT_LIMIT)
						.current_page(1)
						.build()?,
				))
				.build()?,
		)
		.links(link_finalizer.finalize_all(vec![OPDSLink::Link(
			OPDSBaseLinkBuilder::default()
				.href(format!("/opds/v2.0/libraries/{id}/books"))
				.rel(OPDSLinkRel::SelfLink.item())
				.build()?,
		)]))
		.publications(
			OPDSPublication::vec_from_books(
				ctx.conn.as_ref(),
				link_finalizer.clone(),
				library_books,
			)
			.await?,
		)
		.build()?;

	let latest_library_books = OPDSPublicationEntity::find_for_user(&user)
		.filter(media::Column::LibraryId.eq(id.clone()))
		.limit(DEFAULT_LIMIT)
		.order_by_desc(media::Column::CreatedAt)
		.into_model::<OPDSPublicationEntity>()
		.all(ctx.conn.as_ref())
		.await?;
	let latest_books_group = OPDSFeedGroupBuilder::default()
		.metadata(
			OPDSMetadataBuilder::default()
				.title(i18n::translate!(&req, "opds.libraryBooksLatest").to_string())
				.pagination(Some(
					OPDSPaginationMetadataBuilder::default()
						.number_of_items(library_books_count)
						.items_per_page(DEFAULT_LIMIT)
						.current_page(1)
						.build()?,
				))
				.build()?,
		)
		.links(link_finalizer.finalize_all(vec![OPDSLink::Link(
			OPDSBaseLinkBuilder::default()
				.href(format!("/opds/v2.0/libraries/{id}/books/latest"))
				.rel(OPDSLinkRel::SelfLink.item())
				.build()?,
		)]))
		.publications(
			OPDSPublication::vec_from_books(
				ctx.conn.as_ref(),
				link_finalizer.clone(),
				latest_library_books,
			)
			.await?,
		)
		.build()?;

	let library_series = series::Entity::find_for_user(&user)
		.filter(series::Column::LibraryId.eq(id.clone()))
		.limit(DEFAULT_LIMIT)
		.order_by_asc(series::Column::Name)
		.all(ctx.conn.as_ref())
		.await?;
	let library_series_count = series::Entity::find_for_user(&user)
		.filter(series::Column::LibraryId.eq(id.clone()))
		.count(ctx.conn.as_ref())
		.await?;

	let series_group = OPDSFeedGroupBuilder::default()
		.metadata(
			OPDSMetadataBuilder::default()
				.title(i18n::translate!(&req, "opds.librarySeries").to_string())
				.pagination(Some(
					OPDSPaginationMetadataBuilder::default()
						.number_of_items(library_series_count)
						.items_per_page(DEFAULT_LIMIT)
						.current_page(1)
						.build()?,
				))
				.build()?,
		)
		.links(link_finalizer.finalize_all(vec![OPDSLink::Link(
			OPDSBaseLinkBuilder::default()
				.href(format!("/opds/v2.0/libraries/{id}/series"))
				.rel(OPDSLinkRel::SelfLink.item())
				.build()?,
		)]))
		.navigation(
			library_series
				.into_iter()
				.map(OPDSNavigationLink::from)
				.map(|link| link.finalize(&link_finalizer))
				.collect::<Vec<OPDSNavigationLink>>(),
		)
		.build()?;

	Ok(Json(
		OPDSFeedBuilder::default()
			.metadata(OPDSMetadataBuilder::default().title(library.name).build()?)
			.links(link_finalizer.finalize_all(vec![OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href(format!("/opds/v2.0/libraries/{id}"))
					.rel(OPDSLinkRel::SelfLink.item())
					.build()?,
			)]))
			.navigation(vec![
				OPDSNavigationLinkBuilder::default()
					.title(i18n::translate!(&req, "opds.allSeriesFeed").to_string())
					.base_link(
						OPDSBaseLinkBuilder::default()
							.href(
								link_finalizer.format_link(format!(
									"/opds/v2.0/libraries/{id}/series"
								)),
							)
							.rel(OPDSLinkRel::Subsection.item())
							._type(OPDSLinkType::OpdsJson)
							.build()?,
					)
					.build()?,
			])
			.groups(vec![books_group, latest_books_group, series_group])
			.build()?,
	))
}

/// A helper function to fetch books and generate an OPDS feed for a user. This is not a route
#[allow(clippy::too_many_arguments)]
async fn fetch_books_and_generate_feed<C>(
	ctx: &Ctx,
	link_finalizer: OPDSLinkFinalizer,
	for_user: &AuthUser,
	condition: Option<Condition>,
	order: (C, Order),
	in_series: bool,
	pagination: OffsetPagination,
	title: &str,
	subtitle: Option<String>,
	base_url: &str,
) -> APIResult<Json<OPDSFeed>>
where
	C: ColumnTrait,
{
	let take = pagination.limit();

	let order_by_entity = order.0.entity_name().to_string();
	let for_user_id = for_user.id.clone();
	let books = OPDSPublicationEntity::find_for_user(for_user)
		.apply_if(condition.clone(), |query, condition| {
			query.filter(condition)
		})
		.apply_if(
			(order_by_entity == *"reading_sessions").then_some(()),
			|query, _| {
				query.filter(reading_session::Column::UserId.eq(for_user_id.clone()))
			},
		)
		.limit(take)
		.offset(pagination.offset())
		.apply_if(in_series.then_some(()), |query, _| {
			media::Entity::order_in_series(query)
		})
		.apply_if(
			(!in_series).then_some(order),
			|query, (column, direction)| query.order_by(column, direction),
		)
		.into_model::<OPDSPublicationEntity>()
		.all(ctx.conn.as_ref())
		.await?;
	let for_user_id = for_user.id.clone();
	let books_count = OPDSPublicationEntity::find_for_user(for_user)
		.apply_if(condition, |query, condition| query.filter(condition))
		.apply_if(
			(order_by_entity == *"reading_sessions").then_some(()),
			|query, _| {
				query.filter(reading_session::Column::UserId.eq(for_user_id.clone()))
			},
		)
		.count(ctx.conn.as_ref())
		.await?;
	let publications =
		OPDSPublication::vec_from_books(ctx.conn.as_ref(), link_finalizer.clone(), books)
			.await?;

	let has_more = (pagination.offset() + take) < books_count;
	let previous_link = match pagination.previous_page() {
		Some(page) => Some(
			link_finalizer.finalize(OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href(pagination_href(base_url, &pagination, page))
					.rel(OPDSLinkRel::Previous.item())
					.build()?,
			)),
		),
		None => None,
	};

	let next_link = if has_more {
		Some(
			link_finalizer.finalize(OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href(pagination_href(
						base_url,
						&pagination,
						pagination.next_page(),
					))
					.rel(OPDSLinkRel::Next.item())
					.build()?,
			)),
		)
	} else {
		None
	};
	let links = link_finalizer.finalize_all(chain_optional_iter(
		[
			OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href(pagination_href(base_url, &pagination, pagination.page))
					.rel(OPDSLinkRel::SelfLink.item())
					.build()?,
			),
			OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href("/opds/v2.0/catalog".to_string())
					.rel(OPDSLinkRel::Start.item())
					.build()?,
			),
		],
		[previous_link, next_link],
	));

	Ok(Json(
		OPDSFeedBuilder::default()
			.metadata(
				OPDSMetadataBuilder::default()
					.title(title.to_string())
					.subtitle(subtitle)
					.pagination(Some(
						OPDSPaginationMetadataBuilder::default()
							.number_of_items(books_count)
							.items_per_page(take)
							.current_page(pagination.page)
							.build()?,
					))
					.build()?,
			)
			.links(links)
			.publications(publications)
			.build()?,
	))
}

/// A route handler which returns a feed of books for a library.
#[tracing::instrument(skip(ctx))]
async fn browse_library_books(
	State(ctx): State<AppState>,
	HostExtractor(host): HostExtractor,
	Path(id): Path<String>,
	pagination: Query<OffsetPagination>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Json<OPDSFeed>> {
	let user = req.user();
	let title = i18n::translate!(&req, "opds.libraryBooksAll");

	fetch_books_and_generate_feed(
		&ctx,
		OPDSLinkFinalizer::from(host),
		&user,
		Some(Condition::all().add(media::Column::LibraryId.eq(id.clone()))),
		(media::Column::Name, Order::Asc),
		false,
		pagination.0,
		title.as_ref(),
		None,
		format!("/opds/v2.0/libraries/{id}/books").as_str(),
	)
	.await
}

#[tracing::instrument(skip(ctx))]
async fn latest_library_books(
	State(ctx): State<AppState>,
	HostExtractor(host): HostExtractor,
	Path(id): Path<String>,
	pagination: Query<OffsetPagination>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Json<OPDSFeed>> {
	let user = req.user();
	let title = i18n::translate!(&req, "opds.libraryBooksLatest");

	fetch_books_and_generate_feed(
		&ctx,
		OPDSLinkFinalizer::from(host),
		&user,
		Some(Condition::all().add(media::Column::LibraryId.eq(id.clone()))),
		(media::Column::CreatedAt, Order::Desc),
		false,
		pagination.0,
		title.as_ref(),
		None,
		format!("/opds/v2.0/libraries/{id}/books/latest").as_str(),
	)
	.await
}

#[tracing::instrument(skip(ctx))]
async fn browse_library_series(
	State(ctx): State<AppState>,
	HostExtractor(host): HostExtractor,
	Path(id): Path<String>,
	pagination: Query<OffsetPagination>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Json<OPDSFeed>> {
	let user = req.user();
	let library = library::Entity::find_for_user(&user)
		.filter(library::Column::Id.eq(id.clone()))
		.one(ctx.conn.as_ref())
		.await?
		.ok_or(APIError::NotFound("Library not found".to_string()))?;
	let take = pagination.limit();
	let series = series::Entity::find_for_user(&user)
		.filter(series::Column::LibraryId.eq(id.clone()))
		.limit(take)
		.offset(pagination.offset())
		.order_by_asc(series::Column::Name)
		.all(ctx.conn.as_ref())
		.await?;
	let series_count = series::Entity::find_for_user(&user)
		.filter(series::Column::LibraryId.eq(id.clone()))
		.count(ctx.conn.as_ref())
		.await?;
	let link_finalizer = OPDSLinkFinalizer::from(host);
	let base_url = format!("/opds/v2.0/libraries/{id}/series");
	let previous_link = match pagination.previous_page() {
		Some(page) => Some(
			link_finalizer.finalize(OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href(pagination_href(&base_url, &pagination, page))
					.rel(OPDSLinkRel::Previous.item())
					.build()?,
			)),
		),
		None => None,
	};
	let next_link = if (pagination.offset() + take) < series_count {
		Some(
			link_finalizer.finalize(OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href(pagination_href(
						&base_url,
						&pagination,
						pagination.next_page(),
					))
					.rel(OPDSLinkRel::Next.item())
					.build()?,
			)),
		)
	} else {
		None
	};

	Ok(Json(
		OPDSFeedBuilder::default()
			.metadata(
				OPDSMetadataBuilder::default()
					.title(format!(
						"{} {}",
						library.name,
						i18n::translate!(&req, "opds.seriesSuffix")
					))
					// TODO: too tired rn but should be a template value in locale imo
					.pagination(Some(
						OPDSPaginationMetadataBuilder::default()
							.number_of_items(series_count)
							.items_per_page(take)
							.current_page(pagination.page)
							.build()?,
					))
					.build()?,
			)
			.links(
				link_finalizer.finalize_all(chain_optional_iter(
					[
						OPDSLink::Link(
							OPDSBaseLinkBuilder::default()
								.href(pagination_href(
									&base_url,
									&pagination,
									pagination.page,
								))
								.rel(OPDSLinkRel::SelfLink.item())
								.build()?,
						),
						OPDSLink::Link(
							OPDSBaseLinkBuilder::default()
								.href("/opds/v2.0/catalog".to_string())
								.rel(OPDSLinkRel::Start.item())
								.build()?,
						),
					],
					[previous_link, next_link],
				)),
			)
			.navigation(
				series
					.into_iter()
					.map(OPDSNavigationLink::from)
					.map(|link| link.finalize(&link_finalizer))
					.collect::<Vec<_>>(),
			)
			.build()?,
	))
}

#[tracing::instrument(skip(ctx))]
async fn browse_series(
	State(ctx): State<AppState>,
	HostExtractor(host): HostExtractor,
	pagination: Query<OffsetPagination>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Json<OPDSFeed>> {
	let user = req.user();

	let take = pagination.limit();
	let series = series::Entity::find_for_user(&user)
		.limit(take)
		.offset(pagination.offset())
		.order_by_asc(series::Column::Name)
		.all(ctx.conn.as_ref())
		.await?;
	let series_count = series::Entity::find_for_user(&user)
		.count(ctx.conn.as_ref())
		.await?;

	let link_finalizer = OPDSLinkFinalizer::from(host);

	let base_url = "/opds/v2.0/series";
	let previous_link = match pagination.previous_page() {
		Some(page) => Some(
			link_finalizer.finalize(OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href(pagination_href(base_url, &pagination, page))
					.rel(OPDSLinkRel::Previous.item())
					.build()?,
			)),
		),
		None => None,
	};
	let has_more = (pagination.offset() + take) < series_count;
	let next_link = (has_more).then_some(
		link_finalizer.finalize(OPDSLink::Link(
			OPDSBaseLinkBuilder::default()
				.href(pagination_href(
					base_url,
					&pagination,
					pagination.next_page(),
				))
				.rel(OPDSLinkRel::Next.item())
				.build()?,
		)),
	);

	let links = link_finalizer.finalize_all(chain_optional_iter(
		[
			OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href(pagination_href(base_url, &pagination, pagination.page))
					.rel(OPDSLinkRel::SelfLink.item())
					.build()?,
			),
			OPDSLink::Link(
				OPDSBaseLinkBuilder::default()
					.href("/opds/v2.0/catalog".to_string())
					.rel(OPDSLinkRel::Start.item())
					.build()?,
			),
		],
		[previous_link, next_link],
	));

	Ok(Json(
		OPDSFeedBuilder::default()
			.metadata(
				OPDSMetadataBuilder::default()
					.title(i18n::translate!(&req, "opds.browseSeries").to_string())
					.pagination(Some(
						OPDSPaginationMetadataBuilder::default()
							.number_of_items(series_count)
							.items_per_page(take)
							.current_page(pagination.page)
							.build()?,
					))
					.build()?,
			)
			.links(links)
			.navigation(
				series
					.into_iter()
					.map(OPDSNavigationLink::from)
					.map(|link| link.finalize(&link_finalizer))
					.collect::<Vec<OPDSNavigationLink>>(),
			)
			.build()?,
	))
}

#[tracing::instrument(skip(ctx))]
async fn browse_series_by_id(
	State(ctx): State<AppState>,
	HostExtractor(host): HostExtractor,
	pagination: Query<OffsetPagination>,
	Path(id): Path<String>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Json<OPDSFeed>> {
	let user = req.user();

	let series::ModelWithMetadata { series, metadata } =
		series::ModelWithMetadata::find_for_user(&user)
			.filter(series::Column::Id.eq(id.clone()))
			.into_model::<series::ModelWithMetadata>()
			.one(ctx.conn.as_ref())
			.await?
			.ok_or(APIError::NotFound("Series not found".to_string()))?;
	let name = series.name.clone();

	let title = metadata
		.and_then(|m| m.title)
		.or(Some(name))
		// TODO: too tired rn but should be a template value in locale imo
		.unwrap_or_else(|| {
			format!(
				"{}{}",
				i18n::translate!(&req, "opds.seriesFallbackPrefix"),
				id
			)
		});

	fetch_books_and_generate_feed(
		&ctx,
		OPDSLinkFinalizer::from(host),
		&user,
		Some(Condition::all().add(media::Column::SeriesId.eq(id.clone()))),
		(media::Column::Name, Order::Asc),
		true,
		pagination.0,
		&title,
		None,
		&format!("/opds/v2.0/series/{id}"),
	)
	.await
}

/// A route handler which returns a feed of books for a user
#[tracing::instrument(skip(ctx))]
async fn browse_books(
	State(ctx): State<AppState>,
	HostExtractor(host): HostExtractor,
	Query(params): Query<OPDSBrowseParams>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Json<OPDSFeed>> {
	let user = req.user();

	let filter_query_string = params.filter.to_query_string();
	let subtitle = params.filter.subtitle();

	let base_url = if filter_query_string.is_empty() {
		"/opds/v2.0/books/browse".to_string()
	} else {
		format!("/opds/v2.0/books/browse?{filter_query_string}")
	};

	let condition = params.filter.into_condition();
	let title = i18n::translate!(&req, "opds.browseBooks");

	fetch_books_and_generate_feed(
		&ctx,
		OPDSLinkFinalizer::from(host),
		&user,
		condition,
		(media::Column::Name, Order::Asc),
		false,
		params.pagination,
		title.as_ref(),
		subtitle,
		&base_url,
	)
	.await
}

/// A route handler which returns the latest books for a user as an OPDS feed.
#[tracing::instrument(skip(ctx))]
async fn latest_books(
	State(ctx): State<AppState>,
	HostExtractor(host): HostExtractor,
	pagination: Query<OffsetPagination>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Json<OPDSFeed>> {
	let user = req.user();
	let title = i18n::translate!(&req, "opds.latestBooksFeed");

	fetch_books_and_generate_feed(
		&ctx,
		OPDSLinkFinalizer::from(host),
		&user,
		None,
		(media::Column::CreatedAt, Order::Desc),
		false,
		pagination.0,
		title.as_ref(),
		None,
		"/opds/v2.0/books/latest",
	)
	.await
}

/// A route handler which returns the books a user is currently reading. A user is currently reading
/// a book if there exists an active reading session for the user.
///
/// Completed books are not included in this feed.
#[tracing::instrument(skip(ctx))]
async fn keep_reading(
	State(ctx): State<AppState>,
	HostExtractor(host): HostExtractor,
	pagination: Query<OffsetPagination>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Json<OPDSFeed>> {
	let user = req.user();
	let title = i18n::translate!(&req, "opds.currentlyReading");
	let newer_exists = reading_session::Entity::newer_session_exists_subquery();

	fetch_books_and_generate_feed(
		&ctx,
		OPDSLinkFinalizer::from(host),
		&user,
		Some(
			Condition::all()
				.add(reading_session::Column::UserId.eq(user.id.clone()))
				.add(reading_session::Column::Status.eq(ReadingStatus::Reading))
				.add(Expr::expr(Expr::exists(newer_exists)).not()),
		),
		(reading_session::Column::UpdatedAt, Order::Desc),
		false,
		pagination.0,
		title.as_ref(),
		None,
		"/opds/v2.0/books/keep-reading",
	)
	.await
}

#[tracing::instrument(skip(ctx))]
async fn get_book_by_id(
	Path(id): Path<String>,
	HostExtractor(host): HostExtractor,
	State(ctx): State<AppState>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Json<OPDSPublication>> {
	let book = OPDSPublicationEntity::find_for_user(&req.user())
		.filter(media::Column::Id.eq(id.clone()))
		.into_model::<OPDSPublicationEntity>()
		.one(ctx.conn.as_ref())
		.await?
		.ok_or(APIError::NotFound("Book not found".to_string()))?;

	Ok(Json(
		OPDSPublication::from_book(
			ctx.conn.as_ref(),
			OPDSLinkFinalizer::from(host),
			book,
		)
		.await?,
	))
}

/// A route handler which returns a book thumbnail for a user as a valid image response.
#[tracing::instrument(skip(ctx))]
async fn get_book_thumbnail(
	Path(id): Path<String>,
	State(ctx): State<AppState>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<ImageResponse> {
	get_media_thumbnail_by_id(&ctx, &req.user(), id).await
}

/// A route handler which returns a single page of a book for a user as a valid image
/// response.
#[tracing::instrument(skip(ctx))]
async fn get_book_page(
	Path((id, page)): Path<(String, i32)>,
	State(ctx): State<AppState>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<ImageResponse> {
	let book = media::Entity::find_for_user(&req.user())
		.columns(vec![media::Column::Id, media::Column::Path])
		.filter(media::Column::Id.eq(id))
		.into_model::<media::MediaIdentSelect>()
		.one(ctx.conn.as_ref())
		.await?
		.ok_or(APIError::NotFound("Book not found".to_string()))?;

	let (content_type, image_buffer) =
		get_page(PathBuf::from(book.path), page, &ctx.config, None, None).await?;

	Ok(ImageResponse::new(content_type, image_buffer))
}

/// A route handler which returns the progression of a book for a user.
#[tracing::instrument(skip(ctx))]
async fn get_book_progression(
	Path(id): Path<String>,
	State(ctx): State<AppState>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<Json<OPDSProgression>> {
	let user = req.user();
	let newer_exists = reading_session::Entity::newer_session_exists_subquery();

	let active_reading_session = OPDSProgressionEntity::find()
		.filter(
			Condition::all()
				.add(reading_session::Column::UserId.eq(user.id.clone()))
				.add(reading_session::Column::MediaId.eq(id.clone()))
				.add(reading_session::Column::Status.eq(ReadingStatus::Reading))
				.add(Expr::expr(Expr::exists(newer_exists)).not()),
		)
		.into_model::<OPDSProgressionEntity>()
		.one(ctx.conn.as_ref())
		.await?;

	let Some(reading_session) = active_reading_session else {
		return Ok(Json(OPDSProgression::default()));
	};

	Ok(Json(OPDSProgression::new(reading_session)?))
}

/// A route handler which updates the progression of a book for a user
///
/// Returns 201 on success, 409 Conflict if the timestamp is older.
#[tracing::instrument(skip(ctx))]
async fn update_book_progression(
	Path(id): Path<String>,
	State(ctx): State<AppState>,
	Extension(req): Extension<AuthContext>,
	Json(input): Json<OPDSProgression>,
) -> APIResult<(axum::http::StatusCode, Json<OPDSProgression>)> {
	let user = req.user();
	let conn = ctx.conn.as_ref();

	let book = media::Entity::find_for_user(&user)
		.filter(media::Column::Id.eq(id.clone()))
		.one(conn)
		.await?
		.ok_or(APIError::NotFound("Book not found".to_string()))?;

	let existing_session =
		reading_session::Entity::find_latest_for_user_and_media(&user, &id)
			.one(conn)
			.await?;
	let will_create = existing_session.is_none();

	let input_modified = input
		.modified_at()
		.map_err(|e| APIError::BadRequest(format!("Invalid modified timestamp: {e}")))?;

	match existing_session {
		Some(ref session) if session.updated_at.is_some_and(|ts| ts > input_modified) => {
			return Err(APIError::Conflict(
				"Progression timestamp is older than existing session".to_string(),
			));
		},
		_ => {},
	}

	let mut device_id = None;

	if let Some(input_device) = input.device() {
		let composite_id = (input_device.id.clone(), user.id.clone());
		let existing_device = reading_device::Entity::find_by_id(composite_id)
			.one(conn)
			.await?;

		if existing_device.is_none() {
			let device = reading_device::ActiveModel {
				id: Set(input_device.id.clone()),
				name: Set(input_device.name.clone()),
				user_id: Set(user.id.clone()),
				..Default::default()
			};
			match device.insert(conn).await {
				Ok(_) => {
					device_id = Some(input_device.id.clone());
				},
				Err(e) => {
					tracing::error!("Failed to insert reading device: {}", e);
					return Err(APIError::InternalServerError(
						"Failed to insert reading device".to_string(),
					));
				},
			}
		} else {
			device_id = Some(input_device.id.clone());
		}
	}

	let page = input.page();
	let percentage = match page {
		Some(p) => Some(compute_page_based_percentage(p, book.pages)),
		None => input.percentage_completed(),
	};
	let did_complete = match page {
		Some(p) => p >= book.pages,
		None => percentage.unwrap_or_default() >= Decimal::new(1, 0),
	};

	match page {
		Some(p) if book.pages > -1 && (p < 1 || p > book.pages) => {
			return Err(APIError::BadRequest(format!(
				"Page {} is out of bounds (1-{})",
				p, book.pages
			)));
		},
		_ => {},
	}

	let locator = input.locator();
	let progression = NormalizedProgression {
		page,
		locator,
		percentage,
		elapsed_seconds_delta: None,
		did_complete,
		device_id,
		reset_elapsed_seconds: false,
	};

	let txn = conn.begin().await?;
	let session = upsert_reading_session(&txn, &user, &id, progression).await?;
	txn.commit().await?;

	let Some(active_reading_session) = OPDSProgressionEntity::find()
		.filter(reading_session::Column::Id.eq(session.id))
		.into_model::<OPDSProgressionEntity>()
		.one(ctx.conn.as_ref())
		.await?
	else {
		return Err(APIError::InternalServerError(
			"Failed to retrieve updated reading session".to_string(),
		));
	};

	// i doubt it matters but no harm in being a little more precise
	let status_code = if will_create {
		axum::http::StatusCode::CREATED
	} else {
		axum::http::StatusCode::OK
	};

	Ok((
		status_code,
		Json(OPDSProgression::new(active_reading_session)?),
	))
}

/// A route handler which downloads a book for a user.
#[tracing::instrument(skip(ctx))]
async fn download_book(
	Path(id): Path<String>,
	State(ctx): State<AppState>,
	Extension(req): Extension<AuthContext>,
	headers: HeaderMap,
) -> APIResult<impl IntoResponse> {
	serve_media::serve_media_file(req, headers, ctx.conn.as_ref(), id).await
}
