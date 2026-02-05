use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;

use axum::extract::{Json, Multipart, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use calamine::{DataType, HeaderRow, Reader, Xlsx, open_workbook};
use chrono::NaiveDate;
use sanitize_filename::sanitize;
use sea_orm::{ActiveModelTrait, IntoActiveModel};
use sea_orm::{DbConn, DbErr, EntityLoaderTrait, EntityTrait};
use serde::Deserialize;

use crate::AppState;
use crate::util::OneOrMany;

pub(crate) async fn get_attendees(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<OneOrMany<entity::attendee::ModelEx>>, StatusCode> {
    let opt = params.get("capid").map(|s| s.parse::<i32>());

    match opt {
        Some(res) => match res {
            Ok(id) => match entity::attendee::Entity::load()
                .filter_by_id(id)
                .one(&state.db)
                .await
            {
                Ok(o) => match o {
                    Some(model) => Ok(Json(OneOrMany::Single(model))),
                    None => Err(StatusCode::NOT_FOUND),
                },
                Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
            },
            Err(_) => Err(StatusCode::BAD_REQUEST),
        },
        None => Ok(Json(OneOrMany::Multiple(
            entity::attendee::Entity::load()
                .all(&state.db)
                .await
                .unwrap(),
        ))),
    }
}

pub(crate) async fn delete_attendee(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let opt = params.get("capid").map(|s| s.parse::<i32>());

    match opt {
        Some(res) => match res {
            Ok(id) => match entity::attendee::Entity::delete_by_id(id)
                .exec(&state.db)
                .await
            {
                Ok(_) => Ok(()),
                Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
            },
            Err(_) => Err(StatusCode::BAD_REQUEST),
        },
        None => Err(StatusCode::BAD_REQUEST),
    }
}

pub(crate) async fn create_attendee(
    State(state): State<Arc<AppState>>,
    Json(attendee): Json<entity::attendee::Model>,
) -> impl IntoResponse {
    match create(&state.db, attendee).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::BAD_REQUEST,
    }
}

pub(crate) async fn create_attendee_bulk(
    State(state): State<Arc<AppState>>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let mut file_path = String::new();

    while let Some(field) = multipart.next_field().await.unwrap() {
        let file_name = field.file_name().unwrap().to_string();
        let content_type = field.content_type().unwrap().to_string();
        let data = field.bytes().await.unwrap();

        match content_type.as_str() {
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => {
                let mut path = PathBuf::from(dotenvy::var("UPLOADS_PATH").unwrap());
                path.push(format!(
                    "{}_{file_name}",
                    SystemTime::now()
                        .duration_since(SystemTime::UNIX_EPOCH)
                        .unwrap()
                        .as_millis()
                ));

                match tokio::fs::write(&path, data).await {
                    Ok(_) => {}
                    Err(_) => return StatusCode::INTERNAL_SERVER_ERROR,
                }

                file_path = path.to_string_lossy().to_string();
            }
            _ => return StatusCode::BAD_REQUEST,
        }
    }

    read_excel(&state.db, file_path).await
}

async fn create(db: &DbConn, attendee: entity::attendee::Model) -> Result<(), DbErr> {
    match attendee.into_active_model().reset_all().insert(db).await {
        Ok(_) => Ok(()),
        Err(e) => Err(e),
    }
}

async fn read_excel(db: &DbConn, file_path: String) -> StatusCode {
    let mut excel: Xlsx<_> = open_workbook(file_path).unwrap();
    let sheet = excel
        .with_header_row(HeaderRow::FirstNonEmptyRow)
        .worksheet_range("UniversalReport")
        .unwrap();

    for row in sheet.rows().skip(1) {
        let attendee = entity::attendee::Model {
            capid: row[1].get_float().unwrap().round() as i32,
            rank: row[5].get_string().unwrap().to_string(),
            last_name: row[6].get_string().unwrap().to_string(),
            first_name: row[7].get_string().unwrap().to_string(),
            middle_name: row[8].get_string().map(str::to_string),
            unit: format!(
                "{}-{}-{:0>3}",
                row[9].get_string().unwrap(),
                row[10].get_string().unwrap(),
                row[11].get_string().unwrap()
            ),
            gender: row[12].get_string().unwrap().to_string(),
            date_of_birth: {
                let date = row[13].get_string().unwrap();
                NaiveDate::parse_from_str(format!("01/{date}").as_str(), "%d/%m/%y").unwrap()
            },
            age_at_start: row[15].get_float().unwrap().round() as i32,
            age_at_end: row[16].get_float().unwrap().round() as i32,
            height: match row[17].get_float() {
                Some(0.0) => None,
                None => None,
                opt => opt.map(|v| v.round() as i32),
            },
            weight: match row[18].get_float() {
                Some(0.0) => None,
                None => None,
                opt => opt.map(|v| v.round() as i32),
            },
            shirt_size: match row[19].get_string().map(|s| s.trim()) {
                Some("") => None,
                Some("Unavailable") => None,
                None => None,
                opt => opt.map(|s| s.to_string()),
            },
            member_type: row[20].get_string().unwrap().to_string(),
            expiration: {
                let date = row[21].get_string().unwrap();
                NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()
            },
            member_status: row[22].get_string().unwrap().to_string(),
            home_phone: row[23].get_string().map(str::to_string),
            cell_phone: row[24].get_string().map(str::to_string),
            email: row[27].get_string().unwrap().to_string(),
            address_1: row[28].get_string().unwrap().to_string(),
            address_2: row[29].get_string().unwrap().to_string(),
            city: row[30].get_string().unwrap().to_string(),
            state: row[31].get_string().unwrap().to_string(),
            zip_code: row[32].get_string().unwrap().to_string(),
            registration_status: row[35].get_string().unwrap().to_string(),
            is_staff: match row[36].get_string().unwrap() {
                "Yes" => true,
                _ => false,
            },
            registration_id: row[40].get_float().unwrap().round() as i32,
            comments: row[42].get_string().map(str::to_string),
            emergency_contact_name: row[25].get_string().map(str::to_string),
            emergency_contact_number: row[26].get_string().map(str::to_string),
            cadet_parent_phone_primary: row[53].get_string().map(str::to_string),
            cadet_parent_phone_secondary: row[54].get_string().map(str::to_string),
            cadet_parent_email_primary: row[56].get_string().map(str::to_string),
            cadet_parent_email_secondary: row[57].get_string().map(str::to_string),
            unit_commander_name: row[59].get_string().unwrap().to_string(),
            unit_commander_email: row[60].get_string().unwrap().to_string(),
            wing_commander_name: row[61].get_string().unwrap().to_string(),
            wing_commander_email: row[62].get_string().unwrap().to_string(),
            is_pilot: match row[63].get_string().unwrap() {
                "Yes" => true,
                _ => false,
            },
            dl_expiration: match row[64].get_string() {
                Some(" ") => None,
                None => None,
                opt => opt.map(|date| NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            last_encampment: match row[65].get_string() {
                Some(" ") => None,
                None => None,
                opt => opt.map(|date| NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            highest_o_ride: match row[66].get_string().unwrap() {
                "" => None,
                val => match val.parse() {
                    Ok(val) => Some(val),
                    Err(e) => {
                        panic!("Could not parse o-ride number: {e}");
                    }
                },
            },
            aircraft_ground_handling: match row[68].get_string().unwrap() {
                "Not Complete" => None,
                date => Some(NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            wing_runner: match row[69].get_string().unwrap() {
                "Not Complete" => None,
                date => Some(NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            orm_basic: match row[70].get_string().unwrap() {
                "Not Complete" => None,
                date => Some(NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            orm_intermediate: match row[71].get_string().unwrap() {
                "Not Complete" => None,
                date => Some(NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            cppt_expiration: match row[72].get_string().unwrap() {
                "" => None,
                date => Some(NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            monthly_safety: match row[73].get_string().unwrap() {
                "Not Complete" => None,
                date => Some(NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            icut: match row[74].get_string().unwrap() {
                "Not Complete" => None,
                date => Some(NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            is_100: match row[75].get_string().unwrap() {
                "Not Complete" => None,
                date => Some(NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            is_700: match row[76].get_string().unwrap() {
                "Not Complete" => None,
                date => Some(NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            capt_116: match row[77].get_string().unwrap() {
                "Not Complete" => None,
                date => Some(NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            capt_117_part_1: match row[78].get_string().unwrap() {
                "Not Complete" => None,
                date => Some(NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            capt_117_part_2: match row[79].get_string().unwrap() {
                "Not Complete" => None,
                date => Some(NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            capt_117_part_3: match row[80].get_string().unwrap() {
                "Not Complete" => None,
                date => Some(NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            first_aid: match row[81].get_string().unwrap() {
                "Not Complete" => None,
                date => Some(NaiveDate::parse_from_str(date, "%d %b %Y ").unwrap()),
            },
            invoice_id: row[82].get_float().map(|v| v.round() as i32),
            prices_id: row[83].get_float().map(|v| v.round() as i32),
            invoice_status: row[84].get_string().map(str::to_string),
            registered_by: row[87].get_string().map(str::to_string),
        };

        match create(db, attendee).await {
            Ok(_) => {}
            Err(_) => return StatusCode::BAD_REQUEST,
        }
    }

    StatusCode::OK
}

#[derive(Deserialize)]
pub(crate) struct ResetAttendeesParameters {
    file_name: String,
}

pub(crate) async fn reset_attendees(
    State(state): State<Arc<AppState>>,
    Json(data): Json<ResetAttendeesParameters>,
) -> impl IntoResponse {
    match entity::duty_assignment::Entity::delete_many()
        .exec(&state.db)
        .await
    {
        Ok(_) => {}
        Err(e) => {
            println!("{e:#?}");
            return StatusCode::INTERNAL_SERVER_ERROR;
        }
    };

    match entity::attendee::Entity::delete_many()
        .exec(&state.db)
        .await
    {
        Ok(_) => {}
        Err(e) => {
            println!("{e:#?}");
            return StatusCode::INTERNAL_SERVER_ERROR;
        }
    }

    let file_path = format!(
        "{}/{}",
        dotenvy::var("UPLOADS_PATH").unwrap(),
        sanitize(data.file_name)
    );

    read_excel(&state.db, file_path).await
}
