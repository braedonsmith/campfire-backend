use sea_orm::{EnumIter, Iterable};
use sea_orm_migration::prelude::extension::postgres::Type;
use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_type(
                Type::create()
                    .as_enum(Priority::Enum)
                    .values(Priority::iter().skip(1))
                    .to_owned(),
            )
            .await?;

        manager
            .create_type(
                Type::create()
                    .as_enum(Status::Enum)
                    .values(Status::iter().skip(1))
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table("kanban_item")
                    .if_not_exists()
                    .col(pk_auto("id"))
                    .col(string("key").unique_key())
                    .col(string("title"))
                    .col(string("description"))
                    .col(
                        ColumnDef::new("priority")
                            .enumeration(Priority::Enum, Priority::iter().skip(1))
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new("status")
                            .enumeration(Status::Enum, Status::iter().skip(1))
                            .not_null(),
                    )
                    .col(integer_null("assignee_capid"))
                    .col(integer_null("created_by"))
                    .col(date_time_null("due_by"))
                    .col(date_time("created_at"))
                    .col(date_time("updated_at"))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-kanban-assignee")
                            .from("kanban_item", "assignee_capid")
                            .to("attendee", "capid"),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-kanban-creator")
                            .from("kanban_item", "created_by")
                            .to("attendee", "capid"),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table("kanban_item").to_owned())
            .await?;

        manager
            .drop_type(Type::drop().names(["priority", "status"]).to_owned())
            .await
    }
}

#[derive(Iden, EnumIter)]
enum Priority {
    #[iden = "priority"]
    Enum,
    #[iden = "critical"]
    Flight,
    #[iden = "high"]
    Squadron,
    #[iden = "medium"]
    Group,
    #[iden = "low"]
    Wing,
}

#[derive(Iden, EnumIter)]
enum Status {
    #[iden = "status"]
    Enum,
    #[iden = "todo"]
    ToDo,
    #[iden = "inprogress"]
    InProgress,
    #[iden = "inreview"]
    InReview,
    #[iden = "done"]
    Done,
}
