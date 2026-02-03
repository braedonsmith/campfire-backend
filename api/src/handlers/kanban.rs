use std::collections::HashMap;
use std::sync::Arc;

use axum::Json;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use entity::prelude::Attendee;
use sea_orm::ActiveValue::{NotSet, Unchanged};
use sea_orm::{ActiveModelTrait, EntityLoaderTrait, EntityTrait, IntoActiveModel};

use crate::handlers::AppState;
use crate::util::OneOrMany;

pub(crate) async fn get_kanban_items(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<OneOrMany<entity::kanban_item::ModelEx>>, StatusCode> {
    let opt = params.get("id").map(|s| s.parse::<i32>());

    match opt {
        Some(res) => match res {
            Ok(id) => match entity::kanban_item::Entity::load()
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
            entity::kanban_item::Entity::load()
                .with(Attendee)
                .all(&state.db)
                .await
                .unwrap(),
        ))),
    }
}

pub(crate) async fn create_kanban_item(
    State(state): State<Arc<AppState>>,
    Json(model): Json<entity::kanban_item::Model>,
) -> impl IntoResponse {
    let mut active_model = model.into_active_model().reset_all();
    active_model.id = NotSet;

    match active_model.insert(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn update_kanban_item(
    State(state): State<Arc<AppState>>,
    Json(model): Json<entity::kanban_item::Model>,
) -> impl IntoResponse {
    let mut active_model = model.into_active_model().reset_all();
    active_model.id = Unchanged(active_model.id.unwrap());

    match active_model.update(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn delete_kanban_item(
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

    match entity::kanban_item::Entity::delete_by_id(id)
        .exec(&state.db)
        .await
    {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}
