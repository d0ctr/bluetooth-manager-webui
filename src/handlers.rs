use crate::templates::{HtmlTemplate, Scan, ToTemplateStruct};
use crate::bt::Manager;

use axum::http::StatusCode;
use axum::extract::State;

pub async fn health(State(_): State<Manager>) -> StatusCode {
    StatusCode::OK
}

pub async fn scan(State(mgr): State<Manager>) -> askama::Result<HtmlTemplate<Scan>,StatusCode> {
    if let Ok(result) = mgr.scan().await {
        Ok(HtmlTemplate::new(result.to_template_struct()))
    } else {
        Err(StatusCode::INTERNAL_SERVER_ERROR)
    }
}
