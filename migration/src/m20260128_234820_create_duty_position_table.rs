#![cfg_attr(rustfmt, rustfmt_skip)]

use entity::duty_position;
use sea_orm_migration::prelude::extension::postgres::Type;
use sea_orm_migration::sea_orm::{ActiveModelTrait, ActiveValue::Set, EnumIter, Iterable, TransactionTrait};
use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_type(
                Type::create()
                    .as_enum(Scope::Enum)
                    .values(Scope::iter().skip(1))
                    .to_owned()
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table("unit")
                    .if_not_exists()
                    .col(pk_auto("id"))
                    .col(string("name"))
                    .col(string("office_symbol"))
                    .col(integer_null("parent_id"))
                    .col(ColumnDef::new("scope").enumeration(Scope::Enum, Scope::iter().skip(1)).not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-unit-parent")
                            .from("unit", "parent_id")
                            .to("unit", "id")
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table("duty_position")
                    .if_not_exists()
                    .col(pk_auto("id"))
                    .col(string("name"))
                    .col(string("office_symbol"))
                    .col(boolean("only_one"))
                    .col(boolean("senior_only"))
                    .col(boolean("is_primary"))
                    .col(integer_null("next_higher_id"))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-duty-position-next-higher")
                            .from("duty_position", "next_higher_id")
                            .to("duty_position", "id")
                    )
                    .to_owned()
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table("duty_assignment")
                    .if_not_exists()
                    .col(pk_auto("id"))
                    .col(integer("capid"))
                    .col(integer("position_id"))
                    .col(integer("unit_id"))
                    .col(date_time("assigned_at"))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-duty-assignment-assignee")
                            .from("duty_assignment", "capid")
                            .to("attendee", "capid")
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-duty-assignment-position")
                            .from("duty_assignment", "position_id")
                            .to("duty_position", "id")
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-duty-assignment-unit")
                            .from("duty_assignment", "unit_id")
                            .to("unit", "id")
                    )
                    .to_owned()
            )
            .await?;

        let db = manager.get_connection();
        let txn = db.begin().await?;

        macro_rules! input {
            ($name:literal, $office_symbol:literal, $only_one:literal, $senior_only:literal, $is_primary:literal, $next_higher_id:expr) => {
                duty_position::ActiveModel {
                    name: Set($name.to_string()),
                    office_symbol: Set($office_symbol.to_string()),
                    only_one: Set($only_one),
                    senior_only: Set($senior_only),
                    is_primary: Set($is_primary),
                    next_higher_id: Set(Some($next_higher_id)),
                    ..Default::default()
                }
                .insert(&txn)
                .await?
            }
        }

        let cc = duty_position::ActiveModel {
            name: Set("Commander".to_string()),
            office_symbol: Set("CC".to_string()),
            only_one: Set(true),
            senior_only: Set(true),
            is_primary: Set(true),
            next_higher_id: Set(None),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        let fm = input!("Finance Officer", "FM", true, true, true, cc.id);
        input!("Assistant Finance Officer", "FM", false, true, false, fm.id);

        let se = input!("Safety Officer", "SE", true, true, true, cc.id);
        input!("Assistant Safety Officer", "SE", false, true, false, se.id);

        let cds = input!("Deputy Commander for Support", "CDS", true, true, true, cc.id);
        input!("Assistant Deputy Commander for Support", "CDS", true, true, false, cds.id);

        let da = input!("Administrative Officer", "DA", true, true, true, cds.id);
        input!("Assistant Administrative Officer", "DA", false, true, false, da.id);

        let hc = input!("Chaplain", "HC", true, true, true, cds.id);
        input!("Chaplain Assistant", "HC", false, true, false, hc.id);
        input!("Character Development Instructor", "HCI", false, false, false, hc.id);

        let xp = input!("Curriculum and Plans Officer", "XP", true, true, true, cds.id);
        input!("Assistant Curriculum and Plans Officer", "XP", false, true, false, xp.id);
        input!("Instructor", "XP", false, false, false, xp.id);

        let lg = input!("Logistics Officer", "LG", true, true, true, cds.id);
        input!("Assistant Logistics Officer", "LG", false, true, false, lg.id);

        let lgs = input!("Supply Officer", "LGS", true, true, true, lg.id);
        input!("Assistant Supply Officer", "LGS", true, true, true, lgs.id);

        let lgt = input!("Transportation Officer", "LGT", true, true, true, lg.id);
        input!("Assistant Transportation Officer", "LGT", false, true, false, lgt.id);

        let hs = input!("Medical Officer", "HS", true, true, true, cds.id);
        input!("Assistant Medical Officer", "HS", false, true, false, hs.id);

        let pa = input!("Public Affairs Officer", "PA", true, true, true, cds.id);
        input!("Assistant Public Affairs Officer", "PA", false, true, false, pa.id);

        let cdc = input!("Commandant", "CDC", true, true, true, cc.id);

        let cto = input!("Chief Training Officer", "A3", true, true, true, cdc.id);

        let sto = input!("Senior Training Officer", "A3", true, true, true, cto.id);

        let to = input!("Training Officer", "A3", true, true, true, sto.id);
        input!("Assistant Training Officer", "A3", false, true, false, to.id);

        let c_cc = input!("Cadet Commander", "C/CC", true, false, true, cdc.id);

        let c_cdo = input!("Cadet Deputy Commander for Operations", "C/CDO", true, false, true, c_cc.id);

        let c_cc_s = input!("Cadet Commander", "C/CC", true, false, true, c_cdo.id);
        input!("Cadet Deputy Commander", "C/CD", true, false, true, c_cc_s.id);
        input!("Cadet First Sergeant", "C/CCF", true, false, true, c_cc_s.id);

        let c_cc_f = input!("Cadet Commander", "C/CC", true, false, true, c_cc_s.id);
        input!("Cadet Deputy Commander", "C/CD", true, false, true, c_cc_f.id);
        input!("Cadet Flight Sergeant", "C/CCF", true, false, true, c_cc_f.id);

        let c_cds = input!("Cadet Deputy Commander for Support", "C/CDS", true, false, true, c_cc.id);

        let c_da = input!("Cadet Administrative OIC", "C/DA", true, false, true, c_cds.id);
        input!("Cadet Administrative Officer", "C/DA", false, false, false, c_da.id);

        let c_xp = input!("Cadet Curriculum and Plans OIC", "C/XP", true, false, true, c_cds.id);
        input!("Cadet Curriculum and Plans Officer", "C/XP", false, false, false, c_xp.id);

        let c_lg = input!("Cadet Logistics OIC", "C/LG", true, false, true, c_cds.id);
        input!("Cadet Logistics Officer", "C/LG", false, false, false, c_lg.id);

        let c_hs = input!("Cadet Medical OIC", "C/HS", true, false, true, c_cds.id);
        input!("Cadet Medical Officer", "C/HS", false, false, false, c_hs.id);

        let c_pa = input!("Cadet Public Affairs OIC", "C/PA", true, false, true, c_cds.id);
        input!("Cadet Public Affairs Officer", "PA", false, false, false, c_pa.id);

        txn.commit().await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().if_exists().table("duty_assignment").to_owned())
            .await?;

        manager
            .drop_table(Table::drop().if_exists().table("duty_position").to_owned())
            .await?;

        manager
            .drop_table(Table::drop().if_exists().table("unit").to_owned())
            .await?;

        manager
            .drop_type(Type::drop().if_exists().name("scope").to_owned())
            .await
    }
}

#[derive(Iden, EnumIter)]
enum Scope {
    #[iden = "scope"]
    Enum,
    #[iden = "flight"]
    Flight,
    #[iden = "squadron"]
    Squadron,
    #[iden = "group"]
    Group,
    #[iden = "wing"]
    Wing
}
