use sea_orm_migration::prelude::*;

/// Files a scan could not read, so they can be listed per library
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
	async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
		manager
			.create_table(
				Table::create()
					.table(ScanFailures::Table)
					.if_not_exists()
					.col(
						ColumnDef::new(ScanFailures::Path)
							.text()
							.not_null()
							.primary_key(),
					)
					.col(ColumnDef::new(ScanFailures::LibraryId).text().not_null())
					.col(ColumnDef::new(ScanFailures::Kind).text().not_null())
					.col(ColumnDef::new(ScanFailures::Detail).text())
					.col(ColumnDef::new(ScanFailures::Size).big_integer())
					.col(
						ColumnDef::new(ScanFailures::FirstSeen)
							.big_integer()
							.not_null(),
					)
					.col(
						ColumnDef::new(ScanFailures::LastSeen)
							.big_integer()
							.not_null(),
					)
					.foreign_key(
						ForeignKey::create()
							.name("fk-scan_failures-library")
							.from(ScanFailures::Table, ScanFailures::LibraryId)
							.to(Libraries::Table, Libraries::Id)
							.on_delete(ForeignKeyAction::Cascade),
					)
					.to_owned(),
			)
			.await?;
		manager
			.create_index(
				Index::create()
					.name("idx_scan_failures_library_id")
					.table(ScanFailures::Table)
					.col(ScanFailures::LibraryId)
					.if_not_exists()
					.to_owned(),
			)
			.await
	}

	async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
		manager
			.drop_table(
				Table::drop()
					.table(ScanFailures::Table)
					.if_exists()
					.to_owned(),
			)
			.await
	}
}

#[derive(Iden)]
enum ScanFailures {
	Table,
	Path,
	LibraryId,
	Kind,
	Detail,
	Size,
	FirstSeen,
	LastSeen,
}

#[derive(Iden)]
enum Libraries {
	Table,
	Id,
}
