use axum::http::StatusCode;
use models::{entity::user, shared::enums::UserPermission};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, sea_query::Expr};
use serde_json::json;
use stump_server::errors::api_error_message;

use crate::common::{TestApp, account::CreateTestUser};

/// locked accounts cannot make requests with an existing session
#[tokio::test]
async fn test_locked_account_is_rejected() {
	let app = TestApp::new_with_default_user().await;
	let user = CreateTestUser {
		username: "locked-user".to_string(),
		permissions: vec![UserPermission::CreateUser],
		..Default::default()
	}
	.insert(&app)
	.await;

	user::Entity::update_many()
		.filter(user::Column::Id.eq(user.id))
		.col_expr(user::Column::IsLocked, Expr::value(true))
		.exec(app.conn())
		.await
		.expect("should have locked user");

	let response = app
		.server
		.post("/api/graphql")
		.add_header("Authorization", format!("Bearer {}", user.token))
		.json(&json!({
			"query": "mutation CreateUser($input: CreateUserInput!) { createUser(input: $input) { id } }",
			"variables": {
				"input": {
					"username": "should-not-be-created",
					"password": "password",
					"permissions": [],
					"maxSessionsAllowed": null,
					"ageRestriction": null
				}
			}
		}))
		.await;
	response.assert_status(StatusCode::FORBIDDEN);

	let response: serde_json::Value = response.json();
	assert_eq!(response["message"], api_error_message::LOCKED_ACCOUNT);
}
