use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table("attendee")
                    .if_not_exists()
                    .col(integer("capid").primary_key())
                    .col(string("rank"))
                    .col(string("last_name"))
                    .col(string("first_name"))
                    .col(string_null("middle_name"))
                    .col(string("unit"))
                    .col(string("gender"))
                    .col(date("date_of_birth"))
                    .col(integer("age_at_start"))
                    .col(integer("age_at_end"))
                    .col(integer_null("height"))
                    .col(integer_null("weight"))
                    .col(string_null("shirt_size"))
                    .col(string("member_type"))
                    .col(date("expiration"))
                    .col(string("member_status"))
                    .col(string_null("home_phone"))
                    .col(string_null("cell_phone"))
                    .col(string("email"))
                    .col(string("address_1"))
                    .col(string("address_2"))
                    .col(string("city"))
                    .col(string("state"))
                    .col(string("zip_code"))
                    .col(string("registration_status"))
                    .col(boolean("is_staff"))
                    .col(integer("registration_id"))
                    .col(string_null("comments"))
                    .col(string_null("emergency_contact_name"))
                    .col(string_null("emergency_contact_number"))
                    .col(string_null("cadet_parent_phone_primary"))
                    .col(string_null("cadet_parent_phone_secondary"))
                    .col(string_null("cadet_parent_email_primary"))
                    .col(string_null("cadet_parent_email_secondary"))
                    .col(string("unit_commander_name"))
                    .col(string("unit_commander_email"))
                    .col(string("wing_commander_name"))
                    .col(string("wing_commander_email"))
                    .col(boolean("is_pilot"))
                    .col(date_null("dl_expiration"))
                    .col(date_null("last_encampment"))
                    .col(integer_null("highest_o_ride"))
                    .col(date_null("aircraft_ground_handling"))
                    .col(date_null("wing_runner"))
                    .col(date_null("orm_basic"))
                    .col(date_null("orm_intermediate"))
                    .col(date_null("cppt_expiration"))
                    .col(date_null("monthly_safety"))
                    .col(date_null("icut"))
                    .col(date_null("is_100"))
                    .col(date_null("is_700"))
                    .col(date_null("capt_116"))
                    .col(date_null("capt_117_part_1"))
                    .col(date_null("capt_117_part_2"))
                    .col(date_null("capt_117_part_3"))
                    .col(date_null("first_aid"))
                    .col(integer_null("invoice_id"))
                    .col(integer_null("prices_id"))
                    .col(string_null("invoice_status"))
                    .col(string_null("registered_by"))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table("attendee").to_owned())
            .await
    }
}
