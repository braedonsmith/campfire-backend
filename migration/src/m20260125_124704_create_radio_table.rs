use sea_orm_migration::prelude::extension::postgres::Type;
use sea_orm_migration::sea_orm::{EnumIter, Iterable};
use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_type(
                Type::create()
                    .as_enum(RadioForm::Enum)
                    .values(RadioForm::iter().skip(1))
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table("radio_type")
                    .if_not_exists()
                    .col(pk_auto("id"))
                    .col(string("make"))
                    .col(string("model"))
                    .col(
                        ColumnDef::new("form")
                            .enumeration(RadioForm::Enum, RadioForm::iter().skip(1))
                            .not_null(),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table("radio")
                    .if_not_exists()
                    .col(pk_auto("id"))
                    .col(integer("type_id"))
                    .col(string("property_tag_number"))
                    .col(string("owned_by_unit"))
                    .col(integer_null("issued_to"))
                    .col(boolean("in_service"))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-radio-radio-type")
                            .from("radio", "type_id")
                            .to("radio_type", "id"),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-radio-issued-to-capid")
                            .from("radio", "issued_to")
                            .to("attendee", "capid"),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().if_exists().table("radio").to_owned())
            .await?;

        manager
            .drop_table(Table::drop().if_exists().table("radio_type").to_owned())
            .await?;

        manager
            .drop_type(Type::drop().if_exists().name("radio_form").to_owned())
            .await
    }
}

#[derive(Iden, EnumIter)]
enum RadioForm {
    #[iden = "radio_form"]
    Enum,
    #[iden = "mobile"]
    Mobile,
    #[iden = "portable"]
    Portable,
    #[iden = "fixed"]
    Fixed,
}
