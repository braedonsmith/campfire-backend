use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table("headcount")
                    .if_not_exists()
                    .col(pk_auto("id"))
                    .col(string("name"))
                    .col(string("location"))
                    .col(date_time("created_at"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table("headcount_entry")
                    .if_not_exists()
                    .col(pk_auto("id"))
                    .col(integer("headcount_id"))
                    .col(integer("capid"))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-headcount-entry-headcount-id")
                            .from("headcount_entry", "headcount_id")
                            .to("headcount", "id"),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-headcount-entry-capid")
                            .from("headcount_entry", "capid")
                            .to("attendee", "capid"),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx-headcount-id-capid")
                    .table("headcount_entry")
                    .col("headcount_id")
                    .col("capid")
                    .unique()
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_index(
                Index::drop()
                    .if_exists()
                    .name("idx-headcount-id-capid")
                    .to_owned(),
            )
            .await?;

        manager
            .drop_table(
                Table::drop()
                    .if_exists()
                    .table("headcount_entry")
                    .to_owned(),
            )
            .await?;

        manager
            .drop_table(Table::drop().if_exists().table("headcount").to_owned())
            .await
    }
}
