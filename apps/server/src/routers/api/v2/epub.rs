use axum::{
	Extension, Json, Router,
	extract::{Path, Query, State},
	http::header,
	middleware,
	response::{IntoResponse, Response},
	routing::get,
};
use graphql::data::AuthContext;
use models::{
	entity::{media, user::AuthUser},
	shared::readium::{RWPMPositions, RWPManifest},
};
use sea_orm::prelude::*;
use serde::Deserialize;
use std::path::Path as FsPath;

use axum::http::HeaderValue;
use stump_core::{
	media::format::{PublicationResourceData, open_publication},
	readium::{
		ReadiumManifestGenerator,
		search::{EPUB_SEARCH_DEFAULT_LIMIT, EpubSearchOptions, search_publication},
	},
};
use tokio::task::spawn_blocking;
use tokio_util::sync::CancellationToken;

use crate::{
	config::state::AppState,
	errors::{APIError, APIResult},
	middleware::{HostExtractor, auth::auth_middleware, host::HostDetails},
};

/// EPUB package streaming routes.
///
/// Auth model matches comic page streaming: `auth_middleware` plus
/// [`media::Entity::find_for_user`]. These routes do not require
/// `DownloadFile` — that permission applies only to full-archive download
/// via `GET /api/v2/media/{id}/file`.
///
/// Absolute `href`s in RWPM/positions use the request [`HostExtractor`]. Behind
/// a TLS terminator, enable `trust_proxy_headers` and forward
/// `X-Forwarded-Proto` / `Forwarded`.
pub(crate) fn mount(app_state: AppState) -> Router<AppState> {
	Router::new()
		.nest(
			"/epub/{id}",
			Router::new()
				.route("/manifest.json", get(get_epub_manifest))
				.route("/positions.json", get(get_epub_positions))
				.route("/search", get(get_epub_search))
				.route("/resource/{*path}", get(get_epub_resource)),
		)
		.layer(middleware::from_fn_with_state(app_state, auth_middleware))
}

async fn find_ebook_for_user(
	conn: &DatabaseConnection,
	user: &AuthUser,
	id: &str,
) -> APIResult<media::MediaIdentSelect> {
	media::Entity::find_for_user(user)
		.filter(media::Column::Id.eq(id.to_string()))
		.into_model::<media::MediaIdentSelect>()
		.one(conn)
		.await?
		.ok_or_else(|| APIError::NotFound("Book not found".to_string()))
}

/// Resolve the request-scoped base URL used in RWPM absolute resource links.
fn epub_service_base_url(host_details: &HostDetails, id: &str) -> String {
	host_details.url_for_path(&format!("api/v2/epub/{id}"))
}

struct WebPubManifestResponse(RWPManifest);

impl IntoResponse for WebPubManifestResponse {
	fn into_response(self) -> Response {
		(
			[(header::CONTENT_TYPE, "application/webpub+json")],
			Json(self.0),
		)
			.into_response()
	}
}

struct WebPubPositionsResponse(RWPMPositions);

impl IntoResponse for WebPubPositionsResponse {
	fn into_response(self) -> Response {
		(
			[(
				header::CONTENT_TYPE,
				"application/vnd.readium.position-list+json",
			)],
			Json(self.0),
		)
			.into_response()
	}
}

struct PublicationResourceResponse(PublicationResourceData);

impl IntoResponse for PublicationResourceResponse {
	fn into_response(self) -> Response {
		let mut response = self.0.bytes.into_response();
		let content_type =
			HeaderValue::from_str(&self.0.media_type).unwrap_or_else(|err| {
				tracing::warn!(
					?err,
					media_type = %self.0.media_type,
					"Invalid publication resource MIME type; falling back to octet-stream"
				);
				HeaderValue::from_static("application/octet-stream")
			});
		response
			.headers_mut()
			.insert(header::CONTENT_TYPE, content_type);
		response.headers_mut().insert(
			header::X_CONTENT_TYPE_OPTIONS,
			HeaderValue::from_static("nosniff"),
		);
		response
	}
}

fn normalize_request_resource_path(raw: &str) -> APIResult<String> {
	let raw = raw.split_once('#').map(|(p, _)| p).unwrap_or(raw);
	let raw = raw.trim_start_matches('/');
	let mut segments = Vec::new();
	for segment in raw.split('/') {
		if segment.is_empty() || segment == "." {
			continue;
		}
		if segment == ".." {
			return Err(APIError::NotFound("Resource not found".to_string()));
		}
		segments.push(segment);
	}
	if segments.is_empty() {
		return Err(APIError::NotFound("Resource not found".to_string()));
	}
	Ok(segments.join("/"))
}

/// Get the Readium Web Publication Manifest for an epub file
///
/// See: https://readium.org/webpub-manifest/
async fn get_epub_manifest(
	Path(id): Path<String>,
	State(ctx): State<AppState>,
	Extension(req): Extension<AuthContext>,
	HostExtractor(host_details): HostExtractor,
) -> APIResult<WebPubManifestResponse> {
	let AuthContext { user, .. } = req;
	let ebook = find_ebook_for_user(ctx.conn.as_ref(), &user, &id).await?;

	let base_url = epub_service_base_url(&host_details, &id);
	let path = ebook.path.clone();
	let manifest = spawn_blocking(move || {
		let mut publication = open_publication(FsPath::new(&path))?;
		ReadiumManifestGenerator::new(&path, base_url)
			.generate_manifest_from(publication.as_mut())
	})
	.await
	.map_err(|e| APIError::InternalServerError(e.to_string()))??;

	Ok(WebPubManifestResponse(manifest))
}

/// Get the positions list for an epub file
///
/// See: https://readium.org/architecture/models/locators/positions/
async fn get_epub_positions(
	Path(id): Path<String>,
	State(ctx): State<AppState>,
	Extension(req): Extension<AuthContext>,
	HostExtractor(host_details): HostExtractor,
) -> APIResult<WebPubPositionsResponse> {
	let AuthContext { user, .. } = req;
	let ebook = find_ebook_for_user(ctx.conn.as_ref(), &user, &id).await?;

	let base_url = epub_service_base_url(&host_details, &id);
	let path = ebook.path.clone();
	let positions = spawn_blocking(move || {
		let mut publication = open_publication(FsPath::new(&path))?;
		ReadiumManifestGenerator::new(&path, base_url)
			.generate_positions_from(publication.as_mut())
	})
	.await
	.map_err(|e| APIError::InternalServerError(e.to_string()))??;

	Ok(WebPubPositionsResponse(positions))
}

#[derive(Debug, Deserialize)]
struct EpubSearchQueryParams {
	q: String,
	#[serde(default = "default_search_limit")]
	limit: usize,
	cursor: Option<String>,
}

fn default_search_limit() -> usize {
	EPUB_SEARCH_DEFAULT_LIMIT
}

/// Bounded whole-book search over EPUB spine XHTML.
///
/// Returns plain-text excerpts and Readium locators. Does not require
/// `DownloadFile` — the scan never ships the archive to the client.
async fn get_epub_search(
	Path(id): Path<String>,
	Query(params): Query<EpubSearchQueryParams>,
	State(ctx): State<AppState>,
	Extension(req): Extension<AuthContext>,
	HostExtractor(host_details): HostExtractor,
) -> APIResult<impl IntoResponse> {
	let AuthContext { user, .. } = req;
	let ebook = find_ebook_for_user(ctx.conn.as_ref(), &user, &id).await?;
	let base_url = epub_service_base_url(&host_details, &id);

	let cursor = match params.cursor.as_deref() {
		Some(raw) if !raw.is_empty() => Some(EpubSearchOptions::decode_cursor(raw)?),
		_ => None,
	};

	let options = EpubSearchOptions::new(params.q)
		.with_limit(params.limit)
		.with_cursor(cursor);
	options.validate()?;

	let cancel = CancellationToken::new();
	let cancel_for_task = cancel.clone();
	let path = ebook.path.clone();

	// Dropping the request future cancels the token so the blocking scan can stop.
	let _guard = cancel.drop_guard();

	let response = spawn_blocking(move || {
		search_publication(&path, &base_url, options, &cancel_for_task)
	})
	.await
	.map_err(|e| APIError::InternalServerError(e.to_string()))??;

	Ok(Json(response))
}

/// Get a resource from an epub file by package-relative path.
///
/// Paths may be nested (e.g. `OEBPS/Images/cover.jpg`). Axum percent-decodes
/// path segments before extraction.
async fn get_epub_resource(
	Path((id, path)): Path<(String, String)>,
	State(ctx): State<AppState>,
	Extension(req): Extension<AuthContext>,
) -> APIResult<PublicationResourceResponse> {
	let AuthContext { user, .. } = req;
	let ebook = find_ebook_for_user(ctx.conn.as_ref(), &user, &id).await?;

	let normalized = normalize_request_resource_path(&path)?;
	let book_path = ebook.path.clone();
	let resource = spawn_blocking(move || {
		let mut publication = open_publication(FsPath::new(&book_path))?;
		publication.read_resource(&normalized)
	})
	.await
	.map_err(|e| APIError::InternalServerError(e.to_string()))??;

	Ok(PublicationResourceResponse(resource))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_normalize_request_resource_path() {
		assert_eq!(
			normalize_request_resource_path("/OEBPS/Images/cover.jpg#fragment").unwrap(),
			"OEBPS/Images/cover.jpg"
		);
		assert_eq!(
			normalize_request_resource_path("./Text//chapter1.xhtml").unwrap(),
			"Text/chapter1.xhtml"
		);
		assert!(matches!(
			normalize_request_resource_path(""),
			Err(APIError::NotFound(_))
		));
		assert!(matches!(
			normalize_request_resource_path("/#frag"),
			Err(APIError::NotFound(_))
		));
		assert!(matches!(
			normalize_request_resource_path("../secret"),
			Err(APIError::NotFound(_))
		));
		assert!(matches!(
			normalize_request_resource_path("OEBPS/../../etc/passwd"),
			Err(APIError::NotFound(_))
		));
	}
}
