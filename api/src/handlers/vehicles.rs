use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Json};
use chrono::Local;
use entity::prelude::{Attendee, Vehicle, VehicleType};
use sea_orm::{
    ActiveModelTrait, ActiveValue::*, DbErr, EntityLoaderTrait, EntityTrait, IntoActiveModel,
};
use serde::Deserialize;

use crate::AppState;
use crate::util::OneOrMany;

pub(crate) async fn get_all_vehicles(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let vehicles: Vec<entity::vehicle::ModelEx> = Vehicle::load()
        .with(VehicleType)
        .with(Attendee)
        .all(&state.db)
        .await
        .unwrap();

    Json(vehicles)
}

pub(crate) async fn create_new_vehicle(
    State(state): State<Arc<AppState>>,
    Json(vehicle): Json<entity::vehicle::Model>,
) -> impl IntoResponse {
    let active_model = entity::vehicle::ActiveModel {
        id: Set(vehicle.id),
        type_id: Set(vehicle.type_id),
        year: Set(vehicle.year),
        owned_by_unit: Set(vehicle.owned_by_unit),
        issued_to: Set(None),
        in_service: Set(vehicle.in_service),
    };

    match active_model.insert(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(DbErr::RecordNotInserted) => StatusCode::BAD_REQUEST,
        Err(e) => {
            println!("{e:#?}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

pub(crate) async fn delete_vehicle(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let id = match params.get("id") {
        Some(s) => match s.parse() {
            Ok(v) => v,
            Err(_) => return StatusCode::BAD_REQUEST,
        },
        None => return StatusCode::BAD_REQUEST,
    };

    let model = entity::vehicle::ActiveModel {
        id: Set(id),
        ..Default::default()
    };

    match model.delete(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(DbErr::RecordNotFound(_)) => StatusCode::BAD_REQUEST,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn get_all_vehicle_types(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let vehicle_types = VehicleType::find()
        .all(&state.db)
        .await
        .expect("Could not get vehicle types");

    Json(vehicle_types)
}

pub(crate) async fn create_new_vehicle_type(
    State(state): State<Arc<AppState>>,
    Json(vehicle_type): Json<entity::vehicle_type::Model>,
) -> impl IntoResponse {
    let active_model = entity::vehicle_type::ActiveModel {
        id: NotSet,
        make: Set(vehicle_type.make),
        model: Set(vehicle_type.model),
        capacity: Set(vehicle_type.capacity),
    };

    match active_model.insert(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(DbErr::RecordNotInserted) => StatusCode::BAD_REQUEST,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn delete_vehicle_type(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let id = match params.get("id") {
        Some(s) => match s.parse() {
            Ok(v) => v,
            Err(_) => return StatusCode::BAD_REQUEST,
        },
        None => return StatusCode::BAD_REQUEST,
    };

    let model = entity::vehicle_type::ActiveModel {
        id: Set(id),
        ..Default::default()
    };

    match model.delete(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(DbErr::RecordNotFound(_)) => StatusCode::BAD_REQUEST,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

#[derive(Deserialize)]
pub(crate) struct IssueVehicleParameters {
    vehicle_id: i32,
    capid: i32,
}

pub(crate) async fn issue_vehicle(
    State(state): State<Arc<AppState>>,
    Json(data): Json<IssueVehicleParameters>,
) -> impl IntoResponse {
    let model = match Vehicle::find_by_id(data.vehicle_id).one(&state.db).await {
        Ok(opt) => match opt {
            Some(model) => model,
            None => return StatusCode::BAD_REQUEST,
        },
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR,
    };

    let active_model = entity::vehicle::ActiveModel {
        id: Unchanged(model.id),
        type_id: Unchanged(model.type_id),
        year: Unchanged(model.year),
        owned_by_unit: Unchanged(model.owned_by_unit),
        issued_to: Set(Some(data.capid)),
        in_service: Unchanged(model.in_service),
    };

    match active_model.update(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn return_vehicle(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let id: i32 = match params.get("vehicleId") {
        Some(s) => match s.parse() {
            Ok(v) => v,
            Err(_) => return StatusCode::BAD_REQUEST,
        },
        None => return StatusCode::BAD_REQUEST,
    };

    let in_service = match params.get("inService") {
        Some(s) => match s.parse() {
            Ok(b) => b,
            Err(_) => return StatusCode::BAD_REQUEST,
        },
        None => true,
    };

    let model = match Vehicle::find_by_id(id).one(&state.db).await {
        Ok(opt) => match opt {
            Some(model) => model,
            None => return StatusCode::BAD_REQUEST,
        },
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR,
    };

    let active_model = entity::vehicle::ActiveModel {
        id: Unchanged(model.id),
        type_id: Unchanged(model.type_id),
        year: Unchanged(model.year),
        owned_by_unit: Unchanged(model.owned_by_unit),
        issued_to: Set(None),
        in_service: Set(in_service),
    };

    match active_model.update(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn get_inspections(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<OneOrMany<entity::vehicle_inspection::ModelEx>>, StatusCode> {
    let opt = params.get("id").map(|s| s.parse::<i32>());

    match opt {
        Some(res) => match res {
            Ok(id) => match entity::vehicle_inspection::Entity::load()
                .with(Vehicle)
                .with(Attendee)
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
            entity::vehicle_inspection::Entity::load()
                .with(Vehicle)
                .with(Attendee)
                .all(&state.db)
                .await
                .unwrap(),
        ))),
    }
}

#[derive(Deserialize)]
pub(crate) struct StartInspectionParameters {
    vehicle_id: i32,
    capid: i32,
}

pub(crate) async fn start_inspection(
    State(state): State<Arc<AppState>>,
    Json(data): Json<StartInspectionParameters>,
) -> impl IntoResponse {
    let active_model = entity::vehicle_inspection::ActiveModel {
        id: NotSet,
        started_at: Set(Local::now().naive_local()),
        vehicle_id: Set(data.vehicle_id),
        inspector_capid: Set(Some(data.capid)),
        ..Default::default()
    };

    match active_model.insert(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn update_inspection(
    State(state): State<Arc<AppState>>,
    Json(inspection): Json<entity::vehicle_inspection::Model>,
) -> impl IntoResponse {
    let mut model = inspection.into_active_model().reset_all();

    model.id = Unchanged(model.id.unwrap());
    model.started_at = Unchanged(model.started_at.unwrap());
    model.vehicle_id = Unchanged(model.vehicle_id.unwrap());
    model.is_mission_ready = Unchanged(model.is_mission_ready.unwrap());
    model.signed_at = Unchanged(model.signed_at.unwrap());
    model.ic_capid = Unchanged(model.ic_capid.unwrap());
    model.ic_signed_at = Unchanged(model.ic_signed_at.unwrap());

    match model.update(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(DbErr::RecordNotUpdated) => StatusCode::BAD_REQUEST,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

#[derive(Deserialize)]
pub(crate) struct SignInspectionParameters {
    capid: i32,
    is_mission_ready: bool,
}

pub(crate) async fn sign_inspection(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
    Json(data): Json<SignInspectionParameters>,
) -> impl IntoResponse {
    let mut model = match entity::vehicle_inspection::Entity::load()
        .filter_by_id(id)
        .one(&state.db)
        .await
    {
        Ok(model) => match model {
            Some(v) => v.into_active_model(),
            None => return StatusCode::BAD_REQUEST,
        },
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR,
    };

    model.inspector_capid = Set(Some(data.capid));
    model.is_mission_ready = Set(Some(data.is_mission_ready));
    model.signed_at = Set(Some(Local::now().naive_local()));

    match model.update(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(DbErr::RecordNotUpdated) => StatusCode::BAD_REQUEST,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn override_inspection(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
    Json(data): Json<SignInspectionParameters>,
) -> impl IntoResponse {
    let mut model = match entity::vehicle_inspection::Entity::load()
        .filter_by_id(id)
        .one(&state.db)
        .await
    {
        Ok(model) => match model {
            Some(v) => v.into_active_model(),
            None => return StatusCode::BAD_REQUEST,
        },
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR,
    };

    model.ic_capid = Set(Some(data.capid));
    model.ic_signed_at = Set(Some(Local::now().naive_local()));

    match model.update(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(DbErr::RecordNotUpdated) => StatusCode::BAD_REQUEST,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn delete_inspection(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> impl IntoResponse {
    match entity::vehicle_inspection::Entity::delete_by_id(id)
        .exec(&state.db)
        .await
    {
        Ok(_) => StatusCode::OK,
        Err(DbErr::RecordNotFound(_)) => StatusCode::NOT_FOUND,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}
