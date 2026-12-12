use crate::common::{
	TestApp,
	book::{finish_paged_book, start_active_paged_session},
	series::setup_single_series_with_n_books,
};
use models::entity::user;
use sea_orm::prelude::*;
use serde_json::Value;
use tests::fake_data;

async fn fetch_on_deck_nodes(app: &TestApp) -> Vec<Value> {
	let result = app
		.execute_gql(
			r#"
		query OnDeck {
			onDeck {
				nodes {
					id
					libraryId
				}
			}
		}
		"#,
			None,
		)
		.await;

	result
		.get("data")
		.and_then(|data| data.get("onDeck"))
		.and_then(|on_deck| on_deck.get("nodes"))
		.and_then(|nodes| nodes.as_array())
		.expect("should have nodes as an array")
		.to_owned()
}

async fn fetch_keep_reading_nodes(app: &TestApp) -> Vec<Value> {
	let conn = app.conn();
	let current_user = user::Entity::find()
		.one(conn)
		.await
		.expect("db error")
		.expect("default user should exist");

	let result = app
		.execute_gql(
			r#"
           query KeepReading($id: ID!) {
               userById(id: $id) {
                   continueReading {
                       nodes {
                           id
                           libraryId
                       }
                   }
               }
           }
           "#,
			Some(serde_json::json!({
				"id": current_user.id,
			})),
		)
		.await;

	result
		.get("data")
		.and_then(|data| data.get("userById"))
		.and_then(|user| user.get("continueReading"))
		.and_then(|continue_reading| continue_reading.get("nodes"))
		.and_then(|nodes| nodes.as_array())
		.expect("should have nodes as an array")
		.to_owned()
}

async fn fetch_recently_added_nodes(app: &TestApp) -> Vec<Value> {
	let result = app
		.execute_gql(
			r#"
		query RecentlyAdded {
			recentlyAddedMedia {
				nodes {
					id
					libraryId
				}
			}
		}
		"#,
			None,
		)
		.await;

	result
		.get("data")
		.and_then(|data| data.get("recentlyAddedMedia"))
		.and_then(|on_deck| on_deck.get("nodes"))
		.and_then(|nodes| nodes.as_array())
		.expect("should have nodes as an array")
		.to_owned()
}

async fn setup() -> TestApp {
	let app = TestApp::new_with_default_user().await;
	let db = app.conn();

	let image = fake_data::Library {
		id: Some("image".to_string()),
		name: Some("Image".to_string()),
		exclude_from_curation: Some(true),
		..Default::default()
	}
	.insert(db)
	.await;

	let _ = setup_single_series_with_n_books(
		&app,
		fake_data::Series {
			id: Some("black_science".to_string()),
			name: Some("Black Science".to_string()),
			library_id: Some(image.id.clone()),
			..Default::default()
		},
		5,
	)
	.await;

	let _ = setup_single_series_with_n_books(
		&app,
		fake_data::Series {
			id: Some("invincible".to_string()),
			name: Some("Invincible".to_string()),
			library_id: Some(image.id.clone()),
			..Default::default()
		},
		5,
	)
	.await;

	app
}

#[tokio::test]
async fn test_excluded_content_does_not_appear_in_on_deck() {
	let app = setup().await;

	finish_paged_book(&app, "black_science_1").await;
	finish_paged_book(&app, "invincible_1").await;

	assert!(fetch_on_deck_nodes(&app).await.is_empty())
}

#[tokio::test]
async fn test_excluded_content_does_not_appear_in_keep_reading() {
	let app = setup().await;

	start_active_paged_session(&app, "black_science_1", 5).await;
	start_active_paged_session(&app, "invincible_1", 5).await;

	assert!(fetch_keep_reading_nodes(&app).await.is_empty())
}

#[tokio::test]
async fn test_excluded_content_does_not_appear_in_recently_added() {
	let app = setup().await;
	assert!(fetch_recently_added_nodes(&app).await.is_empty())
}
