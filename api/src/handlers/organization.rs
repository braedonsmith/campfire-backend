use std::collections::HashMap;
use std::sync::Arc;

use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use entity::prelude::{Attendee, DutyPosition, Unit};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Unchanged, DbErr, EntityLoaderTrait, EntityTrait,
    IntoActiveModel,
};

use crate::handlers::AppState;
use crate::util::OneOrMany;

pub(crate) async fn get_units(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<OneOrMany<entity::unit::ModelEx>>, StatusCode> {
    let opt = params.get("id").map(|s| s.parse::<i32>());

    match opt {
        Some(res) => match res {
            Ok(id) => match entity::unit::Entity::load()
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
            entity::unit::Entity::load().all(&state.db).await.unwrap(),
        ))),
    }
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
    Query(params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let opt = params.get("id").map(|s| s.parse::<i32>());

    match opt {
        Some(res) => match res {
            Ok(id) => match entity::unit::Entity::delete_by_id(id).exec(&state.db).await {
                Ok(_) => Ok(()),
                Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
            },
            Err(_) => Err(StatusCode::BAD_REQUEST),
        },
        None => Err(StatusCode::BAD_REQUEST),
    }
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

pub(crate) async fn get_duty_assignments(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<OneOrMany<entity::duty_assignment::ModelEx>>, StatusCode> {
    let opt = params.get("capid").map(|s| s.parse::<i32>());

    match opt {
        Some(res) => match res {
            Ok(id) => match entity::duty_assignment::Entity::load()
                .with(Attendee)
                .with(Unit)
                .with(DutyPosition)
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
            entity::duty_assignment::Entity::load()
                .with(Attendee)
                .with(Unit)
                .with(DutyPosition)
                .all(&state.db)
                .await
                .unwrap(),
        ))),
    }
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

pub(crate) async fn revoke_duty(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let opt = params.get("id").map(|s| s.parse::<i32>());

    match opt {
        Some(res) => match res {
            Ok(id) => match entity::duty_assignment::Entity::delete_by_id(id)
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
