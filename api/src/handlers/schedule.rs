use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Json};
use entity::prelude::{Attendee, Location, ScheduleBlock, ScheduleBlockType};
use sea_orm::{ActiveModelTrait, ActiveValue::*, EntityLoaderTrait, EntityTrait, IntoActiveModel};

use crate::AppState;
use crate::util::OneOrMany;

pub(crate) async fn get_schedule_items(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<OneOrMany<entity::schedule_block::ModelEx>>, StatusCode> {
    let opt = params.get("id").map(|s| s.parse::<i32>());

    match opt {
        Some(res) => match res {
            Ok(id) => match entity::schedule_block::Entity::load()
                .with(Attendee)
                .with(Location)
                .with(ScheduleBlockType)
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
            entity::schedule_block::Entity::load()
                .with(Attendee)
                .with(Location)
                .with(ScheduleBlockType)
                .all(&state.db)
                .await
                .unwrap(),
        ))),
    }
}

pub(crate) async fn create_schedule_item(
    State(state): State<Arc<AppState>>,
    Json(model): Json<entity::schedule_block::Model>,
) -> impl IntoResponse {
    let mut active_model = model.into_active_model().reset_all();
    active_model.id = NotSet;

    match active_model.insert(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn update_schedule_item(
    State(state): State<Arc<AppState>>,
    Json(model): Json<entity::schedule_block::Model>,
) -> impl IntoResponse {
    let mut active_model = model.into_active_model().reset_all();
    active_model.id = Unchanged(active_model.id.unwrap());

    match active_model.update(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn delete_schedule_item(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let opt = params.get("id");

    let id = match opt {
        Some(s) => match s.parse::<i32>() {
            Ok(i) => i,
            Err(_) => return StatusCode::BAD_REQUEST,
        },
        None => return StatusCode::BAD_REQUEST,
    };

    match entity::schedule_block::Entity::delete_by_id(id)
        .exec(&state.db)
        .await
    {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn get_locations(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<OneOrMany<entity::location::ModelEx>>, StatusCode> {
    let opt = params.get("id").map(|s| s.parse::<i32>());

    match opt {
        Some(res) => match res {
            Ok(id) => match entity::location::Entity::load()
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
            entity::location::Entity::load()
                .all(&state.db)
                .await
                .unwrap(),
        ))),
    }
}

pub(crate) async fn create_location(
    State(state): State<Arc<AppState>>,
    Json(model): Json<entity::location::Model>,
) -> impl IntoResponse {
    let mut active_model = model.into_active_model().reset_all();
    active_model.id = NotSet;

    match active_model.insert(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn update_location(
    State(state): State<Arc<AppState>>,
    Json(model): Json<entity::location::Model>,
) -> impl IntoResponse {
    let mut active_model = model.into_active_model().reset_all();
    active_model.id = Unchanged(active_model.id.unwrap());

    match active_model.update(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn delete_location(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let opt = params.get("id");

    let id = match opt {
        Some(s) => match s.parse::<i32>() {
            Ok(i) => i,
            Err(_) => return StatusCode::BAD_REQUEST,
        },
        None => return StatusCode::BAD_REQUEST,
    };

    match entity::location::Entity::delete_by_id(id)
        .exec(&state.db)
        .await
    {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn get_block_types(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<OneOrMany<entity::schedule_block_type::ModelEx>>, StatusCode> {
    let opt = params.get("id").map(|s| s.parse::<i32>());

    match opt {
        Some(res) => match res {
            Ok(id) => match entity::schedule_block_type::Entity::load()
                .with(ScheduleBlock)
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
            entity::schedule_block_type::Entity::load()
                .all(&state.db)
                .await
                .unwrap(),
        ))),
    }
}

pub(crate) async fn create_block_type(
    State(state): State<Arc<AppState>>,
    Json(model): Json<entity::schedule_block_type::Model>,
) -> impl IntoResponse {
    let mut active_model = model.into_active_model().reset_all();
    active_model.id = NotSet;

    match active_model.insert(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn update_block_type(
    State(state): State<Arc<AppState>>,
    Json(model): Json<entity::schedule_block_type::Model>,
) -> impl IntoResponse {
    let mut active_model = model.into_active_model().reset_all();
    active_model.id = Unchanged(active_model.id.unwrap());

    match active_model.update(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn delete_block_type(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let opt = params.get("id");

    let id = match opt {
        Some(s) => match s.parse::<i32>() {
            Ok(i) => i,
            Err(_) => return StatusCode::BAD_REQUEST,
        },
        None => return StatusCode::BAD_REQUEST,
    };

    match entity::schedule_block_type::Entity::delete_by_id(id)
        .exec(&state.db)
        .await
    {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}
