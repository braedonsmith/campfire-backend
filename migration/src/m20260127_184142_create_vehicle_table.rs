use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table("vehicle_type")
                    .if_not_exists()
                    .col(pk_auto("id"))
                    .col(string("make"))
                    .col(string("model"))
                    .col(integer("capacity"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table("vehicle")
                    .if_not_exists()
                    .col(integer("id").primary_key())
                    .col(integer("type_id"))
                    .col(integer("year"))
                    .col(string("owned_by_unit"))
                    .col(integer_null("issued_to"))
                    .col(boolean("in_service"))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-vehicle-vehicle-type")
                            .from("vehicle", "type_id")
                            .to("vehicle_type", "id"),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-vehicle-issued-to-capid")
                            .from("vehicle", "issued_to")
                            .to("attendee", "capid"),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table("vehicle_inspection")
                    .if_not_exists()
                    .col(pk_auto("id"))
                    .col(date_time("started_at"))
                    .col(integer("vehicle_id"))
                    .col(boolean_null("windows"))
                    .col(string_null("windows_remarks"))
                    .col(boolean_null("headlights"))
                    .col(string_null("headlights_remarks"))
                    .col(boolean_null("tail_lights"))
                    .col(string_null("tail_lights_remarks"))
                    .col(boolean_null("brake_lights"))
                    .col(string_null("brake_lights_remarks"))
                    .col(boolean_null("turn_signals"))
                    .col(string_null("turn_signals_remarks"))
                    .col(boolean_null("emergency_lights"))
                    .col(string_null("emergency_lights_remarks"))
                    .col(boolean_null("license_plate_light"))
                    .col(string_null("license_plate_light_remarks"))
                    .col(boolean_null("backup_light"))
                    .col(string_null("backup_light_remarks"))
                    .col(boolean_null("backup_alarm"))
                    .col(string_null("backup_alarm_remarks"))
                    .col(boolean_null("wiper_blades"))
                    .col(string_null("wiper_blades_remarks"))
                    .col(boolean_null("horn"))
                    .col(string_null("horn_remarks"))
                    .col(boolean_null("seats"))
                    .col(string_null("seats_remarks"))
                    .col(boolean_null("restraints"))
                    .col(string_null("restraints_remarks"))
                    .col(boolean_null("mirrors"))
                    .col(string_null("mirrors_remarks"))
                    .col(boolean_null("beacon_light"))
                    .col(string_null("beacon_light_remarks"))
                    .col(boolean_null("wiring"))
                    .col(string_null("wiring_remarks"))
                    .col(boolean_null("brakes"))
                    .col(string_null("brakes_remarks"))
                    .col(boolean_null("battery"))
                    .col(string_null("battery_remarks"))
                    .col(boolean_null("brake_fluid"))
                    .col(string_null("brake_fluid_remarks"))
                    .col(boolean_null("exhaust_system"))
                    .col(string_null("exhaust_system_remarks"))
                    .col(boolean_null("oil_level"))
                    .col(string_null("oil_level_remarks"))
                    .col(integer_null("oil_last_change"))
                    .col(boolean_null("coolant"))
                    .col(string_null("coolant_remarks"))
                    .col(boolean_null("belts_hoses"))
                    .col(string_null("belts_hoses_remarks"))
                    .col(boolean_null("transmission"))
                    .col(string_null("transmission_remarks"))
                    .col(boolean_null("battery_cables"))
                    .col(string_null("battery_cables_remarks"))
                    .col(boolean_null("air_filter"))
                    .col(string_null("air_filter_remarks"))
                    .col(boolean_null("body"))
                    .col(string_null("body_remarks"))
                    .col(boolean_null("paint"))
                    .col(string_null("paint_remarks"))
                    .col(boolean_null("bumpers"))
                    .col(string_null("bumpers_remarks"))
                    .col(boolean_null("tire_tread"))
                    .col(string_null("tire_tread_remarks"))
                    .col(boolean_null("tire_gauge_present"))
                    .col(integer_null("front_recommended_pressure"))
                    .col(integer_null("rear_recommended_pressure"))
                    .col(integer_null("left_front_pressure"))
                    .col(integer_null("right_front_pressure"))
                    .col(integer_null("left_rear_pressure"))
                    .col(integer_null("right_rear_pressure"))
                    .col(boolean_null("logbook_present"))
                    .col(boolean_null("registration_present"))
                    .col(string_null("registration_present_remarks"))
                    .col(boolean_null("registration_current"))
                    .col(string_null("registration_current_remarks"))
                    .col(boolean_null("insurance_present"))
                    .col(string_null("insurance_present_remarks"))
                    .col(boolean_null("insurance_current"))
                    .col(string_null("insurance_current_remarks"))
                    .col(boolean_null("capf_132_present"))
                    .col(string_null("capf_132_present_remarks"))
                    .col(boolean_null("capf_132_current"))
                    .col(string_null("capf_132_current_remarks"))
                    .col(boolean_null("capf_132_signed"))
                    .col(string_null("capf_132_signed_remarks"))
                    .col(boolean_null("first_aid_kit_present"))
                    .col(string_null("first_aid_kit_present_remarks"))
                    .col(boolean_null("toolkit_present"))
                    .col(string_null("toolkit_present_remarks"))
                    .col(boolean_null("toolkit_secured"))
                    .col(string_null("toolkit_secured_remarks"))
                    .col(boolean_null("survival_kit_present"))
                    .col(string_null("survival_kit_present_remarks"))
                    .col(boolean_null("survival_kit_current"))
                    .col(boolean_null("is_mission_ready"))
                    .col(integer_null("inspector_capid"))
                    .col(date_time_null("signed_at"))
                    .col(integer_null("ic_capid"))
                    .col(date_time_null("ic_signed_at"))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-vehicle-inspection-vehicle")
                            .from("vehicle_inspection", "vehicle_id")
                            .to("vehicle", "id"),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-vehicle-inspection-inspector-capid")
                            .from("vehicle_inspection", "inspector_capid")
                            .to("attendee", "capid"),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-vehicle-inspection-ic-capid")
                            .from("vehicle_inspection", "ic_capid")
                            .to("attendee", "capid"),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(
                Table::drop()
                    .if_exists()
                    .table("vehicle_inspection")
                    .to_owned(),
            )
            .await?;

        manager
            .drop_table(Table::drop().if_exists().table("vehicle").to_owned())
            .await?;

        manager
            .drop_table(
                Table::drop()
                    .if_exists()
                    .table("vehicle_type")
                    .to_owned(),
            )
            .await
    }
}
