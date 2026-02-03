use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use entity::prelude::{Attendee, DutyAssignment, DutyPosition, Unit};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Unchanged, DbErr, EntityLoaderTrait, EntityTrait,
    IntoActiveModel,
};

use crate::handlers::AppState;

#[axum::debug_handler]
pub(crate) async fn get_all_units(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<entity::unit::Model>>, StatusCode> {
    let models = Unit::find()
        .all(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(models))
}

pub(crate) async fn create_unit(
    State(state): State<Arc<AppState>>,
    Json(unit): Json<entity::unit::Model>,
) -> Result<(), StatusCode> {
    unit.into_active_model()
        .insert(&state.db)
        .await
        .map_err(|e| match e {
            DbErr::RecordNotInserted => StatusCode::BAD_REQUEST,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        })?;

    Ok(())
}

pub(crate) async fn get_unit(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Result<Json<entity::unit::ModelEx>, StatusCode> {
    let model = entity::unit::Entity::load()
        .filter_by_id(id)
        .one(&state.db)
        .await
        .map_err(|e| match e {
            DbErr::RecordNotFound(_) => StatusCode::NOT_FOUND,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        })?;

    match model {
        Some(m) => Ok(Json(m)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

pub(crate) async fn update_unit(
    State(state): State<Arc<AppState>>,
    Json(unit): Json<entity::unit::Model>,
) -> Result<(), StatusCode> {
    let mut active_model = unit.into_active_model().reset_all();
    active_model.id = Unchanged(active_model.id.unwrap());

    active_model.update(&state.db).await.map_err(|e| match e {
        DbErr::RecordNotInserted => StatusCode::BAD_REQUEST,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    })?;

    Ok(())
}

pub(crate) async fn delete_unit(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Result<(), StatusCode> {
    entity::unit::Entity::delete_by_id(id)
        .exec(&state.db)
        .await
        .map_err(|e| match e {
            DbErr::RecordNotFound(_) => StatusCode::NOT_FOUND,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        })?;

    Ok(())
}

pub(crate) async fn get_all_duty_positions(
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    let models = entity::duty_position::Entity::find()
        .all(&state.db)
        .await
        .expect("Could not get duty positions");

    Json(models)
}

pub(crate) async fn get_all_assignments(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let models = entity::duty_assignment::Entity::load()
        .with(Attendee)
        .with(DutyPosition)
        .with(Unit)
        .all(&state.db)
        .await
        .expect("Could not get duty assignments");

    Json(models)
}

pub(crate) async fn assign_duty(
    State(state): State<Arc<AppState>>,
    Json(duty): Json<entity::duty_assignment::Model>,
) -> Result<(), StatusCode> {
    duty.into_active_model()
        .insert(&state.db)
        .await
        .map_err(|e| match e {
            DbErr::RecordNotInserted => StatusCode::BAD_REQUEST,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        })?;

    Ok(())
}

pub(crate) async fn get_assignment(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> impl IntoResponse {
    let model = DutyAssignment::load()
        .filter_by_id(id)
        .one(&state.db)
        .await
        .map_err(|e| match e {
            DbErr::RecordNotFound(_) => StatusCode::NOT_FOUND,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        })?;

    match model {
        Some(m) => Ok(Json(m)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

pub(crate) async fn revoke_duty(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Result<(), StatusCode> {
    entity::duty_assignment::Entity::delete_by_id(id)
        .exec(&state.db)
        .await
        .map_err(|e| match e {
            DbErr::RecordNotFound(_) => StatusCode::NOT_FOUND,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        })?;

    Ok(())
}
