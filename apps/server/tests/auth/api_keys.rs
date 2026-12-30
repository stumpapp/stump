use axum::http::StatusCode;
use models::shared::{api_key::APIKeyPermissions, enums::UserPermission};
use sea_orm::{ActiveModelTrait, ActiveValue::Set, IntoActiveModel};
use tests::fake_data;

use crate::common::{
	TestApp, api_key::create_api_key_for_user, assert::assert_forbidden,
};

/// an api key is rejected after its owner loses `AccessApiKeys`
#[tokio::test]
async fn test_api_key_is_rejected_after_owner_loses_access_to_feature() {
	let app = TestApp::new().await;
	let user = fake_data::User {
		username: "beckychambers".to_string(),
		permissions: Some(vec![UserPermission::AccessApiKeys]),
		..Default::default()
	}
	.insert(app.conn())
	.await;
	let (api_key, _) = create_api_key_for_user(&app, &user, None).await;
	let response = app
		.server
		.post("/api/graphql")
		.add_header("Authorization", format!("Bearer {api_key}"))
		.json(&serde_json::json!({"query": "query { me { id } }"}))
		.await;
	response.assert_status_ok();

	let mut updated_user = user.into_active_model();
	updated_user.permissions = Set(None);
	updated_user
		.update(app.conn())
		.await
		.expect("should have updated user");

	let response = app
		.server
		.post("/api/graphql")
		.add_header("Authorization", format!("Bearer {api_key}"))
		.json(&serde_json::json!({"query": "query { me { id } }"}))
		.await;
	response.assert_status(StatusCode::UNAUTHORIZED);
}

/// an api key cannot grant permissions its owner does not have
#[tokio::test]
async fn test_api_key_cannot_exceed_owner_permissions() {
	let app = TestApp::new().await;
	let user = fake_data::User {
		username: "marthawells".to_string(),
		permissions: Some(vec![UserPermission::AccessApiKeys]),
		..Default::default()
	}
	.insert(app.conn())
	.await;
	let (api_key, _) = create_api_key_for_user(
		&app,
		&user,
		Some(APIKeyPermissions::Custom(vec![UserPermission::CreateUser])),
	)
	.await;

	let response = app
		.server
		.post("/api/graphql")
		.add_header("Authorization", format!("Bearer {api_key}"))
		.json(&serde_json::json!({
			"query": "mutation CreateUser($input: CreateUserInput!) { createUser(input: $input) { id } }",
			"variables": {
				"input": {
					"username": "created-with-overprivileged-key",
					"password": "password",
					"permissions": [],
					"maxSessionsAllowed": null,
					"ageRestriction": null
				}
			}
		}))
		.await;
	response.assert_status_ok();
	// ^ gql will have errors but ok status, which reads funny but i promise is intended
	let response: serde_json::Value = response.json();
	assert_forbidden(&response);
}
