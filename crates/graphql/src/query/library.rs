use std::collections::HashMap;

use async_graphql::{Context, ID, Object, Result};
use models::{
	entity::{
		last_library_visit,
		library::{self, LibraryModelOrderBy},
	},
	shared::{
		alphabet::{AvailableAlphabet, EntityLetter},
		ordering::{OrderDirection, OrderingField},
	},
};
use sea_orm::{
	ExprTrait, FromQueryResult, Order, QueryOrder, QuerySelect, QueryTrait, prelude::*,
};

use crate::{
	data::{AuthContext, CoreContext},
	guard::PermissionGuard,
	object::{library::Library, missing_entity::MissingEntity, stats::LibraryStats},
	order::OrderSpec,
	pagination::{
		CursorPaginationInfo, OffsetPaginationInfo, PaginatedResponse, Pagination,
		PaginationValidator,
	},
	utils::db_statement,
};
use models::shared::enums::UserPermission;
use stump_core::scan::failures::{self, ScanFailure};

#[derive(Default)]
pub struct LibraryQuery;

fn default_order_by_vec() -> Vec<LibraryModelOrderBy> {
	// Default ordering for libraries, can be customized as needed
	vec![LibraryModelOrderBy {
		field: library::LibraryModelOrdering::Name,
		direction: OrderDirection::Asc,
	}]
}

#[Object]
impl LibraryQuery {
	async fn libraries(
		&self,
		ctx: &Context<'_>,
		#[graphql(default_with = "default_order_by_vec()")] order_by: Vec<
			LibraryModelOrderBy,
		>,
		#[graphql(default, validator(custom = "PaginationValidator"))]
		pagination: Pagination,
		search: Option<String>,
	) -> Result<PaginatedResponse<Library>> {
		let AuthContext { user, .. } = ctx.data::<AuthContext>()?;
		let conn = ctx.data::<CoreContext>()?.conn.as_ref();

		let spec = order_by
			.iter()
			.fold(OrderSpec::new(), |spec, o| spec.by(&o.field, o.direction))
			.then(library::Column::Id, Order::Asc);
		let query = spec.apply(library::Entity::find_for_user(user).apply_if(
			search,
			|query, search| {
				query.filter(
					library::Column::Name
						.contains(search.clone())
						.or(library::Column::Path.contains(search)),
				)
			},
		));

		match pagination.resolve() {
			Pagination::Cursor(info) => {
				let mut query = query;
				if let Some(ref id) = info.after {
					let cursor = library::Entity::find_for_user(user)
						.filter(library::Column::Id.eq(id.clone()))
						.one(conn)
						.await?
						.ok_or("Cursor not found")?;
					let mut values = order_by
						.iter()
						.map(|o| cursor.get(o.field.column()))
						.collect::<Vec<_>>();
					values.push(cursor.get(library::Column::Id));
					query = query.filter(spec.sorts_after(&values));
				}

				let models = query.limit(info.limit).all(conn).await?;
				let current_cursor =
					info.after.or_else(|| models.first().map(|l| l.id.clone()));
				let next_cursor = match models.last().map(|l| l.id.clone()) {
					Some(id) if models.len() == info.limit as usize => Some(id),
					_ => None,
				};

				Ok(PaginatedResponse {
					nodes: models.into_iter().map(Library::from).collect(),
					page_info: CursorPaginationInfo {
						current_cursor,
						next_cursor,
						limit: info.limit,
					}
					.into(),
				})
			},
			Pagination::Offset(info) => {
				let count = query.clone().count(conn).await?;

				let models = query
					.offset(info.offset())
					.limit(info.limit())
					.all(conn)
					.await?;

				Ok(PaginatedResponse {
					nodes: models.into_iter().map(Library::from).collect(),
					page_info: OffsetPaginationInfo::new(info, count).into(),
				})
			},
			Pagination::None(_) => {
				let models = query.all(conn).await?;
				let count = models.len().try_into()?;
				Ok(PaginatedResponse {
					nodes: models.into_iter().map(Library::from).collect(),
					page_info: OffsetPaginationInfo::unpaged(count).into(),
				})
			},
		}
	}

	async fn library_by_id(&self, ctx: &Context<'_>, id: ID) -> Result<Option<Library>> {
		let AuthContext { user, .. } = ctx.data::<AuthContext>()?;
		let conn = ctx.data::<CoreContext>()?.conn.as_ref();

		let model = library::Entity::find_for_user(user)
			.filter(library::Column::Id.eq(id.to_string()))
			.one(conn)
			.await?;

		Ok(model.map(Library::from))
	}

	/// Returns the available alphabet for all libraries in the server
	async fn libraries_alphabet(
		&self,
		ctx: &Context<'_>,
	) -> Result<HashMap<String, i64>> {
		let conn = ctx.data::<CoreContext>()?.conn.as_ref();

		let query_result = conn
			.query_all_raw(db_statement(
				conn,
				r"
				SELECT
					substr(libraries.name, 1, 1) AS letter,
					COUNT(DISTINCT libraries.id) AS count
				FROM
					libraries
				GROUP BY
					letter
				ORDER BY
					letter ASC;
				",
				[],
			))
			.await?;

		let result = query_result
			.into_iter()
			.map(|res| EntityLetter::from_query_result(&res, "").map_err(|e| e.into()))
			.collect::<Result<Vec<EntityLetter>>>()?;

		let alphabet = AvailableAlphabet::from(result);

		Ok(alphabet.get())
	}

	async fn libraries_stats(&self, ctx: &Context<'_>) -> Result<LibraryStats> {
		let AuthContext { user, .. } = ctx.data::<AuthContext>()?;
		let conn = ctx.data::<CoreContext>()?.conn.as_ref();

		let all_stats =
			LibraryStats::fetch(conn, None, user.id.to_string(), false).await?;

		Ok(all_stats)
	}

	async fn number_of_libraries(&self, ctx: &Context<'_>) -> Result<u64> {
		let AuthContext { user, .. } = ctx.data::<AuthContext>()?;
		let conn = ctx.data::<CoreContext>()?.conn.as_ref();

		let count = library::Entity::find_for_user(user).count(conn).await?;

		Ok(count)
	}

	async fn last_visited_library(&self, ctx: &Context<'_>) -> Result<Option<Library>> {
		let AuthContext { user, .. } = ctx.data::<AuthContext>()?;
		let conn = ctx.data::<CoreContext>()?.conn.as_ref();

		let last_visited = last_library_visit::Entity::find()
			.filter(last_library_visit::Column::UserId.eq(user.id.to_string()))
			.find_also_related(library::Entity)
			.order_by_desc(last_library_visit::Column::Timestamp)
			.one(conn)
			.await?
			.and_then(|(_visit, library)| library.map(Library::from));

		Ok(last_visited)
	}

	/// Files of a library which the scanner could not read, e.g. broken downloads
	#[graphql(guard = "PermissionGuard::one(UserPermission::ManageLibrary)")]
	async fn library_scan_failures(
		&self,
		ctx: &Context<'_>,
		library_id: ID,
	) -> Result<Vec<ScanFailure>> {
		let conn = ctx.data::<CoreContext>()?.conn.as_ref();
		Ok(failures::list(conn, library_id.as_str()).await?)
	}

	#[graphql(guard = "PermissionGuard::one(UserPermission::ManageLibrary)")]
	async fn library_missing_entities(
		&self,
		ctx: &Context<'_>,
		library_id: ID,
		#[graphql(default, validator(custom = "PaginationValidator"))]
		pagination: Pagination,
	) -> Result<PaginatedResponse<MissingEntity>> {
		let conn = ctx.data::<CoreContext>()?.conn.as_ref();
		let library_id = library_id.to_string();

		let offset_pagination = match pagination.resolve() {
			Pagination::Offset(info) => info,
			_ => {
				return Err(
					"Only offset pagination is supported for missing entities".into()
				);
			},
		};

		let missing_entities_sql = r#"
			SELECT m.id, m.name, m."path", 'BOOK' AS type FROM media m
			WHERE m.status <> 'READY' AND m.library_id = $1
			UNION ALL
			SELECT s.id, s.name, s."path", 'SERIES' AS type FROM series s
			WHERE s.library_id = $1 AND (
				s.status <> 'READY' OR NOT EXISTS (
					SELECT 1 FROM media m WHERE m.series_id = s.id
				)
			)
		"#;
		let total_count_result = conn
			.query_one_raw(db_statement(
				conn,
				format!(
					"SELECT COUNT(*) AS count FROM ({missing_entities_sql}) AS missing_entities"
				),
				[library_id.as_str().into()],
			))
			.await?
			.ok_or("Failed to count missing entities")?;
		let total_count: i64 = total_count_result.try_get("", "count")?;

		if total_count == 0 {
			return Ok(PaginatedResponse {
				nodes: vec![],
				page_info: OffsetPaginationInfo::unpaged(0).into(),
			});
		}

		let offset = offset_pagination.offset();
		let limit = offset_pagination.limit();

		let result = conn
			.query_all_raw(db_statement(
				conn,
				format!(
					r#"
					SELECT * FROM ({missing_entities_sql}) AS missing_entities
					ORDER BY COALESCE("path", name) ASC, id ASC
					LIMIT $2 OFFSET $3
				"#
				),
				[library_id.as_str().into(), limit.into(), offset.into()],
			))
			.await?;

		let missing_entities = result
			.into_iter()
			.map(|res| MissingEntity::from_query_result(&res, "").map_err(|e| e.into()))
			.collect::<Result<Vec<MissingEntity>>>()?;

		Ok(PaginatedResponse {
			nodes: missing_entities,
			page_info: OffsetPaginationInfo::new(
				offset_pagination,
				total_count.try_into()?,
			)
			.into(),
		})
	}
}
