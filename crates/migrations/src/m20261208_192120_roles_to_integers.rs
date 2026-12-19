use sea_orm::{DbBackend, Statement};
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
	async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
		let conn = manager.get_connection();

		if conn.get_database_backend() == DbBackend::Postgres {
			return Ok(());
		}

		for statement in [
			"ALTER TABLE smart_list_access_rules ADD COLUMN role_int INTEGER NOT NULL DEFAULT 1",
			r#"
				UPDATE smart_list_access_rules
				SET role_int = CASE role
					WHEN 'READER' THEN 1
					WHEN 'COLLABORATOR' THEN 2
					WHEN 'CO_CREATOR' THEN 3
					ELSE COALESCE(CAST(role AS INTEGER), 1)
				END
			"#,
			"ALTER TABLE smart_list_access_rules DROP COLUMN role",
			"ALTER TABLE smart_list_access_rules RENAME COLUMN role_int TO role",
		] {
			conn.execute_raw(Statement::from_string(
				DbBackend::Sqlite,
				statement.to_string(),
			))
			.await?;
		}

		Ok(())
	}

	/// no down for this one, we don't want to go back as it would just reintroduce the bug
	async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
		Ok(())
	}
}
