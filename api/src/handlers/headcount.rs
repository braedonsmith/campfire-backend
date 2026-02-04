use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Json, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use entity::headcount_entry;
use entity::prelude::{Attendee, HeadcountEntry};
use sea_orm::EntityLoaderTrait;
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::{NotSet, Set},
    ColumnTrait, DbErr, EntityTrait, ExprTrait, QueryFilter,
};
use serde::Deserialize;

use crate::AppState;
use crate::util::OneOrMany;

pub(crate) async fn get_headcounts(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<OneOrMany<entity::headcount::ModelEx>>, StatusCode> {
    let opt = params.get("capid").map(|s| s.parse::<i32>());

    match opt {
        Some(res) => match res {
            Ok(id) => match entity::headcount::Entity::load()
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
            entity::headcount::Entity::load()
                .with(Attendee)
                .all(&state.db)
                .await
                .unwrap(),
        ))),
    }
}

pub(crate) async fn delete_headcount(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let opt = params.get("id").map(|s| s.parse::<i32>());

    match opt {
        Some(res) => match res {
            Ok(id) => match entity::headcount::Entity::delete_by_id(id)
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

pub(crate) async fn create_headcount(
    State(state): State<Arc<AppState>>,
    headcount: Json<entity::headcount::Model>,
) -> impl IntoResponse {
    let active_model = entity::headcount::ActiveModel {
        id: NotSet,
        name: Set(headcount.0.name),
        location: Set(headcount.0.location),
        created_at: Set(headcount.0.created_at),
    };

    match active_model.insert(&state.db).await {
        Ok(_) => StatusCode::OK,
        Err(DbErr::RecordNotInserted) => StatusCode::BAD_REQUEST,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

#[derive(Deserialize)]
pub(crate) struct ManageHeadcountParameters {
    headcount_id: i32,
    capid: i32,
    adding: bool,
}

pub(crate) async fn manage_headcount(
    State(state): State<Arc<AppState>>,
    Json(data): Json<ManageHeadcountParameters>,
) -> impl IntoResponse {
    if data.adding {
        let active_model = entity::headcount_entry::ActiveModel {
            id: NotSet,
            headcount_id: Set(data.headcount_id),
            capid: Set(data.capid),
        };

        match active_model.insert(&state.db).await {
            Ok(_) => StatusCode::OK,
            Err(DbErr::RecordNotInserted) => StatusCode::BAD_REQUEST,
            Err(DbErr::Query(_)) => StatusCode::BAD_REQUEST,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        }
    } else {
        match HeadcountEntry::delete_many()
            .filter(
                headcount_entry::Column::Capid
                    .eq(data.capid)
                    .and(headcount_entry::Column::HeadcountId.eq(data.headcount_id)),
            )
            .exec(&state.db)
            .await
        {
            Ok(_) => StatusCode::OK,
            Err(DbErr::RecordNotFound(_)) => StatusCode::BAD_REQUEST,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}
