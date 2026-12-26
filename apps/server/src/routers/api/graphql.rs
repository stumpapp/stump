use crate::middleware::{auth::auth_middleware, host::HostExtractor};
use async_graphql::http::{ALL_WEBSOCKET_PROTOCOLS, Credentials, GraphiQLSource};
use async_graphql_axum::{
	GraphQLProtocol, GraphQLRequest, GraphQLResponse, GraphQLWebSocket,
};
use axum::{
	Extension, Router,
	extract::{State, ws::WebSocketUpgrade},
	middleware,
	response::{Html, IntoResponse},
	routing::{get, post},
};

use graphql::{
	data::{AuthContext, ServiceContext},
	schema::{AppSchema, build_schema},
};
use models::shared::enums::UserPermission;
use tower_sessions::Session;

use crate::{config::state::AppState, errors::APIError};

pub(crate) async fn mount(app_state: AppState) -> Router<AppState> {
	let schema = build_schema(app_state.clone()).await;

	let mut method_router = post(graphql_handler);
	if app_state.config.enable_playground || cfg!(debug_assertions) {
		method_router = method_router.get(playground);
	}

	Router::new()
		.route("/", method_router)
		.route("/ws", get(graphql_subscription_handler))
		.layer(middleware::from_fn_with_state(app_state, auth_middleware))
		.layer(Extension(schema))
}

// TODO: Consider new user permission
async fn playground(
	Extension(req_ctx): Extension<AuthContext>,
	State(ctx): State<AppState>,
) -> Result<impl IntoResponse, APIError> {
	if !req_ctx
		.user()
		.has_permission(UserPermission::AccessGraphQLPlayground)
	{
		return Err(APIError::NotFound("Not found".to_string()));
	}

	Ok(Html(
		GraphiQLSource::build()
			.endpoint(&format!("{}/api/graphql", ctx.config.base_path))
			.subscription_endpoint(&format!("{}/api/graphql/ws", ctx.config.base_path))
			.credentials(Credentials::Include)
			.finish(),
	))
}

async fn graphql_handler(
	schema: Extension<AppSchema>,
	Extension(auth): Extension<AuthContext>,
	HostExtractor(details): HostExtractor,
	session: Session,
	req: GraphQLRequest,
) -> GraphQLResponse {
	let mut req = req.into_inner();
	req = req.data(auth);
	req = req.data(ServiceContext::from(details));
	req = req.data(session);
	schema.execute(req).await.into()
}

async fn graphql_subscription_handler(
	schema: Extension<AppSchema>,
	State(ctx): State<AppState>,
	Extension(auth): Extension<AuthContext>,
	protocol: GraphQLProtocol,
	websocket: WebSocketUpgrade,
) -> impl IntoResponse {
	let mut data = async_graphql::Data::default();
	data.insert(auth);
	data.insert(ctx);

	websocket
		.protocols(ALL_WEBSOCKET_PROTOCOLS)
		.on_upgrade(move |stream| {
			GraphQLWebSocket::new(stream, schema.0, protocol)
				.with_data(data)
				.serve()
		})
}
