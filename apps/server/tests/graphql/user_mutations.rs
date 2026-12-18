use crate::common::{
	TestApp,
	account::CreateTestUser,
	assert::{assert_forbidden, assert_no_errors},
};
use graphql::input::user::AgeRestrictionInput;
use models::shared::enums::UserPermission;
use serde_json::json;

// TODO: split this into multiple files? if gets closer to 1k, i guess. for now is fine

const UPDATE_VIEWER: &str = r#"
mutation UpdateViewer($input: UpdateUserInput!) {
    updateViewer(input: $input) {
        id
        username
        maxSessionsAllowed
        permissions
        ageRestriction { age restrictOnUnset }
    }
}
"#;

const UPDATE_USER: &str = r#"
mutation UpdateUser($id: ID!, $input: UpdateUserInput!) {
    updateUser(id: $id, input: $input) {
        id
        username
        maxSessionsAllowed
        permissions
        ageRestriction { age restrictOnUnset }
    }
}
"#;

const CREATE_USER: &str = r#"
mutation CreateUser($input: CreateUserInput!) {
    createUser(input: $input) {
        id
        username
        permissions
    }
}
"#;

fn permissions_from(response: &serde_json::Value, mutation: &str) -> Vec<String> {
	response["data"][mutation]["permissions"]
		.as_array()
		.unwrap_or(&vec![])
		.iter()
		.filter_map(|v| v.as_str().map(String::from))
		.collect()
}

/// a regular user cannot update their own permissions via `updateViewer`. it will not
/// error, but the permissions will not be updated
#[tokio::test]
async fn test_regular_user_cannot_change_own_permissions_via_update_viewer() {
	let app = TestApp::new_with_default_user().await;
	let user = CreateTestUser {
		username: "self-update-viewer".to_string(),
		..Default::default()
	}
	.insert(&app)
	.await;

	let response = app
		.execute_gql_with_token(
			UPDATE_VIEWER,
			Some(json!({ "input": {
				"username": &user.username,
				"permissions": ["MANAGE_USERS", "MANAGE_LIBRARY", "DOWNLOAD_FILE"],
				"maxSessionsAllowed": null,
				"ageRestriction": null
			}})),
			&user.token,
		)
		.await;

	assert_no_errors(&response);
	let perms = permissions_from(&response, "updateViewer");
	assert!(
		perms.is_empty(),
		"permissions should be unchanged (empty), got: {perms:?}"
	);
}

/// same as above, but via `updateUser` instead of `updateViewer`
#[tokio::test]
async fn test_regular_user_cannot_update_own_permissions_via_update_user() {
	let app = TestApp::new_with_default_user().await;
	let user = CreateTestUser {
		username: "self-update-user".to_string(),
		..Default::default()
	}
	.insert(&app)
	.await;

	let response = app
		.execute_gql_with_token(
			UPDATE_USER,
			Some(json!({
				"id": user.id,
				"input": {
					"username": &user.username,
					"permissions": ["MANAGE_USERS"],
					"maxSessionsAllowed": null,
					"ageRestriction": null
				}
			})),
			&user.token,
		)
		.await;

	assert_no_errors(&response);
	let perms = permissions_from(&response, "updateUser");
	assert!(
		perms.is_empty(),
		"permissions should be unchanged (empty), got: {perms:?}"
	);
}

/// a regular user with age restriction must not be able to remove their restriction
#[tokio::test]
async fn test_regular_user_cannot_remove_own_age_restriction() {
	let app = TestApp::new_with_default_user().await;
	let user = CreateTestUser {
		username: "age-restrict-bypass".to_string(),
		age_restriction: Some(AgeRestrictionInput {
			age: 13,
			restrict_on_unset: true,
		}),
		..Default::default()
	}
	.insert(&app)
	.await;

	let response = app
		.execute_gql_with_token(
			UPDATE_VIEWER,
			Some(json!({ "input": {
				"username": &user.username,
				"permissions": [],
				"maxSessionsAllowed": null,
				"ageRestriction": null   // attempt to clear the restriction
			}})),
			&user.token,
		)
		.await;

	assert_no_errors(&response);
	let ar = &response["data"]["updateViewer"]["ageRestriction"];
	assert!(
		!ar.is_null(),
		"age restriction should NOT have been removed, but got null"
	);
	assert_eq!(
		ar["age"],
		json!(13),
		"age restriction age should still be 13"
	);
}

/// a regular user must not be able to raise their own session cap
#[tokio::test]
async fn test_regular_user_cannot_change_own_max_sessions_allowed() {
	let app = TestApp::new_with_default_user().await;
	let user = CreateTestUser {
		username: "session-cap-bypass".to_string(),
		..Default::default()
	}
	.insert(&app)
	.await;

	let response = app
		.execute_gql_with_token(
			UPDATE_VIEWER,
			Some(json!({ "input": {
				"username": &user.username,
				"permissions": [],
				"maxSessionsAllowed": 99,   // attempt to raise the cap
				"ageRestriction": null
			}})),
			&user.token,
		)
		.await;

	assert_no_errors(&response);
	let cap = &response["data"]["updateViewer"]["maxSessionsAllowed"];
	assert!(
		cap.is_null(),
		"maxSessionsAllowed should still be null, got: {cap}"
	);
}

/// a user with ManageUsers can grant permissions they effectively have via association
#[tokio::test]
async fn test_manage_users_can_set_inherited_permissions_on_another_user() {
	let app = TestApp::new_with_default_user().await;

	let manager = CreateTestUser {
		username: "manager-sets-perms".to_string(),
		permissions: vec![UserPermission::ManageUsers],
		..Default::default()
	}
	.insert(&app)
	.await;

	let target = CreateTestUser {
		username: "managed-perms-target".to_string(),
		..Default::default()
	}
	.insert(&app)
	.await;

	let response = app
		.execute_gql_with_token(
			UPDATE_USER,
			Some(json!({
				"id": target.id,
				"input": {
					"username": target.username,
					"permissions": ["CREATE_USER"], // via ManageUsers
					"maxSessionsAllowed": null,
					"ageRestriction": null
				}
			})),
			&manager.token,
		)
		.await;

	assert_no_errors(&response);
	let perms = permissions_from(&response, "updateUser");
	assert!(
		perms.iter().any(|p| p == "CREATE_USER"),
		"CREATE_USER should be present after manager update, got: {perms:?}"
	);
}

/// a regular user without `CreateUser` cannot create another user
#[tokio::test]
async fn test_create_user_requires_create_user_permission() {
	let app = TestApp::new_with_default_user().await;
	let user = CreateTestUser {
		username: "oromei".to_string(),
		..Default::default()
	}
	.insert(&app)
	.await;

	let response = app
		.execute_gql_with_token(
			CREATE_USER,
			Some(json!({
				"input": {
					"username": "should-not-be-created",
					"password": "password",
					"permissions": [],
					"maxSessionsAllowed": null,
					"ageRestriction": null
				}
			})),
			&user.token,
		)
		.await;

	assert_forbidden(&response);
}

/// a user with ManageUsers cannot grant permissions they do not effectively have when creating a user
#[tokio::test]
async fn test_manage_users_create_user_filters_ungrantable_permissions() {
	let app = TestApp::new_with_default_user().await;

	let manager = CreateTestUser {
		username: "manager-creates-user".to_string(),
		permissions: vec![UserPermission::ManageUsers],
		..Default::default()
	}
	.insert(&app)
	.await;

	let response = app
		.execute_gql_with_token(
			CREATE_USER,
			Some(json!({
				"input": {
					"username": "created-by-manager",
					"password": "password",
					"permissions": ["CREATE_USER", "DOWNLOAD_FILE", "MANAGE_SERVER"],
					"maxSessionsAllowed": null,
					"ageRestriction": null
				}
			})),
			&manager.token,
		)
		.await;
	// ^ do not have DownloadFile nor ManageServer

	assert_no_errors(&response);
	let perms = permissions_from(&response, "createUser");
	assert!(
		perms.iter().any(|p| p == "CREATE_USER"),
		"CREATE_USER should be present after manager create, got: {perms:?}"
	);
	assert!(
		!perms.iter().any(|p| p == "DOWNLOAD_FILE"),
		"DOWNLOAD_FILE should have been filtered out, got: {perms:?}"
	);
	assert!(
		!perms.iter().any(|p| p == "MANAGE_SERVER"),
		"MANAGE_SERVER should have been filtered out, got: {perms:?}"
	);
}

/// a user with ManageUsers can set another user's age restriction
#[tokio::test]
async fn test_manage_users_can_set_age_restriction_on_another_user() {
	let app = TestApp::new_with_default_user().await;

	let manager = CreateTestUser {
		username: "manager-sets-ar".to_string(),
		permissions: vec![UserPermission::ManageUsers],
		..Default::default()
	}
	.insert(&app)
	.await;

	let target = CreateTestUser {
		username: "managed-ar-target".to_string(),
		..Default::default()
	}
	.insert(&app)
	.await;

	let response = app
		.execute_gql_with_token(
			UPDATE_USER,
			Some(json!({
				"id": target.id,
				"input": {
					"username": target.username,
					"permissions": [],
					"maxSessionsAllowed": null,
					"ageRestriction": { "age": 18, "restrictOnUnset": false }
				}
			})),
			&manager.token,
		)
		.await;

	assert_no_errors(&response);
	let ar = &response["data"]["updateUser"]["ageRestriction"];
	assert!(
		!ar.is_null(),
		"ageRestriction should have been set by manager"
	);
	assert_eq!(ar["age"], json!(18));
}

/// a user with ManageUsers cannot grant ManageServer to another user
#[tokio::test]
async fn test_manage_users_cannot_grant_manage_server() {
	let app = TestApp::new_with_default_user().await;

	let manager = CreateTestUser {
		username: "manager-no-escalate".to_string(),
		permissions: vec![UserPermission::ManageUsers],
		..Default::default()
	}
	.insert(&app)
	.await;

	let target = CreateTestUser {
		username: "escalation-target".to_string(),
		..Default::default()
	}
	.insert(&app)
	.await;

	let response = app
		.execute_gql_with_token(
			UPDATE_USER,
			Some(json!({
				"id": target.id,
				"input": {
					"username": &target.username,
					"permissions": ["MANAGE_SERVER"],
					"maxSessionsAllowed": null,
					"ageRestriction": null
				}
			})),
			&manager.token,
		)
		.await;

	let perms = permissions_from(&response, "updateUser");
	assert!(
		!perms.iter().any(|p| p == "MANAGE_SERVER"),
		"should not have worked, got: {perms:?}"
	);
}

/// a user cannot strip a permission they don't have from another user
#[tokio::test]
async fn test_user_cannot_strip_permissions_they_dont_have() {
	let app = TestApp::new_with_default_user().await;

	let manager = CreateTestUser {
		username: "user-who-cannot-remove".to_string(),
		permissions: vec![UserPermission::ManageUsers],
		..Default::default()
	}
	.insert(&app)
	.await;

	let target = CreateTestUser {
		username: "user-to-be-stripped".to_string(),
		permissions: vec![UserPermission::DownloadFile],
		..Default::default()
	}
	.insert(&app)
	.await;

	let response = app
		.execute_gql_with_token(
			UPDATE_USER,
			Some(json!({
				"id": target.id,
				"input": {
					"username": &target.username,
					"permissions": [], // i.e., empty to attempt strip
					"maxSessionsAllowed": null,
					"ageRestriction": null
				}
			})),
			&manager.token,
		)
		.await;

	assert_no_errors(&response);
	let perms = permissions_from(&response, "updateUser");
	assert!(
		perms.iter().any(|p| p == "DOWNLOAD_FILE"),
		"should not have worked, got: {perms:?}"
	);
}

/// a user can strip permissions if they themselves have them
#[tokio::test]
async fn test_user_can_strip_permissions_they_have() {
	let app = TestApp::new_with_default_user().await;

	let manager = CreateTestUser {
		username: "user-who-can-remove".to_string(),
		permissions: vec![UserPermission::ManageUsers, UserPermission::DownloadFile],
		..Default::default()
	}
	.insert(&app)
	.await;

	let target = CreateTestUser {
		username: "user-to-be-stripped".to_string(),
		permissions: vec![UserPermission::DownloadFile],
		..Default::default()
	}
	.insert(&app)
	.await;

	let response = app
		.execute_gql_with_token(
			UPDATE_USER,
			Some(json!({
				"id": target.id,
				"input": {
					"username": &target.username,
					"permissions": [],
					"maxSessionsAllowed": null,
					"ageRestriction": null
				}
			})),
			&manager.token,
		)
		.await;

	assert_no_errors(&response);
	let perms = permissions_from(&response, "updateUser");
	assert!(
		!perms.iter().any(|p| p == "DOWNLOAD_FILE"),
		"should have been stripped, got: {perms:?}"
	);
}

/// a user with ManageUsers permission cannot update their own permissions via `updateUser`
#[tokio::test]
async fn test_manage_users_cannot_update_own_permissions_via_self_update() {
	let app = TestApp::new_with_default_user().await;
	let manager = CreateTestUser {
		username: "manager-self-update".to_string(),
		permissions: vec![UserPermission::ManageUsers],
		..Default::default()
	}
	.insert(&app)
	.await;

	let response = app
		.execute_gql_with_token(
			UPDATE_USER,
			Some(json!({
				"id": manager.id,
				"input": {
					"username": &manager.username,
					"permissions": ["MANAGE_USERS", "MANAGE_LIBRARY", "MANAGE_SERVER"],
					"maxSessionsAllowed": null,
					"ageRestriction": null
				}
			})),
			&manager.token,
		)
		.await;

	assert_no_errors(&response);
	let perms = permissions_from(&response, "updateUser");
	assert!(
		!perms.iter().any(|p| p == "MANAGE_LIBRARY"),
		"MANAGE_LIBRARY must not be self-granted, got: {perms:?}"
	);
	assert!(
		!perms.iter().any(|p| p == "MANAGE_SERVER"),
		"MANAGE_SERVER must not be self-granted, got: {perms:?}"
	);
}

/// a user without ManageServer should not be able to manage a user with ManageServer
#[tokio::test]
async fn test_manage_users_cannot_manage_admin_account() {
	let app = TestApp::new_with_default_user().await;

	let manager = CreateTestUser {
		username: "manager".to_string(),
		permissions: vec![
			UserPermission::ManageUsers,
			UserPermission::LockUser,
			UserPermission::ManageUserSessions,
		],
		..Default::default()
	}
	.insert(&app)
	.await;

	let admin = CreateTestUser {
		username: "server-admin".to_string(),
		permissions: vec![UserPermission::ManageServer],
		..Default::default()
	}
	.insert(&app)
	.await;

	let response = app
		.execute_gql_with_token(
			UPDATE_USER,
			Some(json!({
				"id": admin.id,
				"input": {
					"username": "muhahahahahaaha-enjoy-your-new-username-sucker",
					"password": "youwillnevergetaccessagain!",
					"permissions": [],
					"maxSessionsAllowed": null,
					"ageRestriction": null
				}
			})),
			&manager.token,
		)
		.await;
	assert_forbidden(&response);

	let response = app
		.execute_gql_with_token(
			r#"mutation DeleteUserSessions($id: ID!) { deleteUserSessions(id: $id) }"#,
			Some(json!({ "id": admin.id })),
			&manager.token,
		)
		.await;
	assert_forbidden(&response);

	let response = app
		.execute_gql_with_token(
			r#"mutation LockUser($id: ID!, $lock: Boolean!) { updateUserLockStatus(id: $id, lock: $lock) { id } }"#,
			Some(json!({ "id": admin.id, "lock": true })),
			&manager.token,
		)
		.await;
	assert_forbidden(&response);

	let response = app
		.execute_gql_with_token(
			r#"mutation DeleteUserAvatar($id: ID!) { deleteUserAvatar(id: $id) { id } }"#,
			Some(json!({ "id": admin.id })),
			&manager.token,
		)
		.await;
	assert_forbidden(&response);

	let response = app
		.execute_gql_with_token(
			r#"mutation DeleteUser($id: ID!) { deleteUser(id: $id) { id } }"#,
			Some(json!({ "id": admin.id })),
			&manager.token,
		)
		.await;
	assert_forbidden(&response);
}

/// a user with ManageServer should be able to manage another user with ManageServer
#[tokio::test]
async fn test_admin_can_manage_another_admin() {
	let app = TestApp::new_with_default_user().await;
	let admin_actor = CreateTestUser {
		username: "server-admin-one".to_string(),
		permissions: vec![UserPermission::ManageServer],
		..Default::default()
	}
	.insert(&app)
	.await;
	let admin_target = CreateTestUser {
		username: "server-admin-two".to_string(),
		permissions: vec![UserPermission::ManageServer],
		..Default::default()
	}
	.insert(&app)
	.await;

	let response = app
		.execute_gql_with_token(
			UPDATE_USER,
			Some(json!({
				"id": admin_target.id,
				"input": {
					"username": "muhahahahahaaha-enjoy-your-new-username-sucker",
					"password": null,
					"permissions": ["MANAGE_SERVER"],
					"maxSessionsAllowed": null,
					"ageRestriction": null
				}
			})),
			&admin_actor.token,
		)
		.await;
	assert_no_errors(&response);

	let response = app
		.execute_gql_with_token(
			r#"mutation LockUser($id: ID!, $lock: Boolean!) { updateUserLockStatus(id: $id, lock: $lock) { id } }"#,
			Some(json!({ "id": admin_target.id, "lock": true })),
			&admin_actor.token,
		)
		.await;
	assert_no_errors(&response);

	let response = app
		.execute_gql_with_token(
			r#"mutation LockUser($id: ID!, $lock: Boolean!) { updateUserLockStatus(id: $id, lock: $lock) { id } }"#,
			Some(json!({ "id": admin_target.id, "lock": false })),
			&admin_actor.token,
		)
		.await;
	assert_no_errors(&response);

	let response = app
		.execute_gql_with_token(
			r#"mutation DeleteUserSessions($id: ID!) { deleteUserSessions(id: $id) }"#,
			Some(json!({ "id": admin_target.id })),
			&admin_actor.token,
		)
		.await;
	assert_no_errors(&response);

	let response = app
		.execute_gql_with_token(
			r#"mutation DeleteUserAvatar($id: ID!) { deleteUserAvatar(id: $id) { id } }"#,
			Some(json!({ "id": admin_target.id })),
			&admin_actor.token,
		)
		.await;
	assert_no_errors(&response);

	let response = app
		.execute_gql_with_token(
			r#"mutation DeleteUser($id: ID!) { deleteUser(id: $id) { id } }"#,
			Some(json!({ "id": admin_target.id })),
			&admin_actor.token,
		)
		.await;
	assert_no_errors(&response);
}

/// a user with ManageUsers permission cannot update their own permissions via `updateViewer`
#[tokio::test]
async fn test_manage_users_cannot_update_own_permissions_via_update_viewer() {
	let app = TestApp::new_with_default_user().await;
	let manager = CreateTestUser {
		username: "manager-viewer-update".to_string(),
		permissions: vec![UserPermission::ManageUsers],
		..Default::default()
	}
	.insert(&app)
	.await;

	let response = app
		.execute_gql_with_token(
			UPDATE_VIEWER,
			Some(json!({ "input": {
				"username": &manager.username,
				"permissions": ["MANAGE_USERS", "MANAGE_LIBRARY", "MANAGE_SERVER"],
				"maxSessionsAllowed": null,
				"ageRestriction": null
			}})),
			&manager.token,
		)
		.await;

	assert_no_errors(&response);
	let perms = permissions_from(&response, "updateViewer");
	assert!(
		!perms.iter().any(|p| p == "MANAGE_LIBRARY"),
		"MANAGE_LIBRARY must not be self-granted via updateViewer, got: {perms:?}"
	);
}
