use entity::schedule_block_type;
use sea_orm_migration::sea_orm::{ActiveModelTrait, ActiveValue::Set, TransactionTrait};
use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table("schedule_block_type")
                    .if_not_exists()
                    .col(pk_auto("id"))
                    .col(string_uniq("code"))
                    .col(string("name"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table("location")
                    .if_not_exists()
                    .col(pk_auto("id"))
                    .col(string("name"))
                    .col(string("address_1"))
                    .col(string("address_2"))
                    .col(string("city"))
                    .col(string("state"))
                    .col(string("zip_code"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table("schedule_block")
                    .if_not_exists()
                    .col(pk_auto("id"))
                    .col(integer("type_id"))
                    .col(integer_null("unit_id"))
                    .col(string("name"))
                    .col(integer_null("location_id"))
                    .col(integer_null("facilitator_capid"))
                    .col(date_time("start_time"))
                    .col(date_time("end_time"))
                    .col(boolean("is_approved"))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-schedule-block-type")
                            .from("schedule_block", "type_id")
                            .to("schedule_block_type", "id"),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-schedule-block-unit")
                            .from("schedule_block", "unit_id")
                            .to("unit", "id"),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-schedule-block-facilitator")
                            .from("schedule_block", "facilitator_capid")
                            .to("attendee", "capid"),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-schedule-block-location")
                            .from("schedule_block", "location_id")
                            .to("location", "id"),
                    )
                    .to_owned(),
            )
            .await?;

        let db = manager.get_connection();
        let txn = db.begin().await?;

        macro_rules! input {
            ($code:literal, $name:literal) => {
                schedule_block_type::ActiveModel {
                    code: Set($code.to_string()),
                    name: Set($name.to_string()),
                    ..Default::default()
                }
                .insert(&txn)
                .await?
            };
        }

        input!("A1", "Academic Foundations I - Aviation");
        input!("A2", "Academic Foundations II - Space");
        input!("A3", "Military Airpower");
        input!("A4", "Aerospace Hands-On, Tours, Flying");
        input!("A5", "Introduction to the Cyber Domain");
        input!("A10", "Cadet Handbook");

        input!("C1", "Honor Agreement");
        input!("C2", "Core Values");
        input!("C3", "Becoming a Core Values Leader");
        input!("C4", "Drug-Free Lifestyle");
        input!("C5", "Individual Advisory (Students)");
        input!("C6", "Individual Advisory (Cadre)");
        input!("C7", "Flight Advisory");
        input!("C8", "Character Development & DDR Electives");
        input!("C9", "Graduation Ceremonies & C/CC Charge");

        input!("F1", "Fit to Fly");
        input!("F2", "Daily Calisthenics");
        input!("F3", "Daily Sports");
        input!("F4", "Team Fitness Challenge");

        input!("L1", "Report to Flights");
        input!("L2", "Initial Skills Assessment");
        input!("L3", "Dormitory Orientation & Prep");
        input!("L4", "Group Reveille Formation");
        input!("L5", "Group Retreat Formation");
        input!("L6", "Drill & Ceremonies");
        input!("L6A", "Marching To/From Activities");
        input!("L6B", "Drill Competition");
        input!("L7", "Graduation Parade");
        input!("L10", "Wingmen & The Warrior Spirit");
        input!("L11", "Discipline: Your Key to Success");
        input!("L12", "The Leadership Concept");
        input!("L13", "Teamwork for Performance");
        input!("L20", "Dormitory Inspection #1 (Flight)");
        input!("L21", "Dormitory & Uniform Inspection #2 (Flight)");
        input!("L22", "Dormitory & Uniform Inspection #3 (Squadron)");
        input!("L23", "Dormitory & Uniform Inspection #4 (Squadron)");
        input!("L24", "Dormitory & Uniform Inspection #5 (Group)");
        input!("L25", "Drill & Ceremonies Final Evaluation");
        input!("L30", "Team Leadership Problem #1");
        input!("L30A", "Team Leadership Problem #1 Repeat");
        input!("L31", "Team Leadership Problem #2");
        input!("L31A", "Team Leadership Problem #2 Repeat");
        input!("L32", "Team Leadership Problem #3");
        input!("L40", "Leadership Electives");

        input!("X1", "Student Reception");
        input!("X2", "Welcome, Overview, & Safety");
        input!("X3", "Parents' Orientation");
        input!("X4", "Contraband Shakedown");
        input!("X5", "First Call & Morning Medications");
        input!("X6", "Shower, Dress, & Dormitory Prep");
        input!("X7", "Breakfast");
        input!("X8", "Lunch");
        input!("X9", "Dinner");
        input!("X11", "Flight Time");
        input!("X12", "Showers & Blister Check");
        input!("X13", "Personal Time");
        input!("X15", "Squadron Training Meeting");
        input!("X16", "Group Training Meeting");
        input!("X18", "Dining-In");
        input!("X19", "Encampment Critique");
        input!("X20", "Packing, Cleanup, Load Luggage");
        input!("X21", "Dismissal & Departure");
        input!("X22", "Debriefing & Lessons Learned");
        input!("X23", "Required Staff Training");
        input!("X24", "Travel Time");

        txn.commit().await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table("schedule_block").to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table("location").to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table("schedule_block_type").to_owned())
            .await
    }
}
