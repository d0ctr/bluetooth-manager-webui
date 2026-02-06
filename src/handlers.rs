use crate::templates::{HtmlTemplate, Scan, ToTemplateStruct};
use crate::bt::{Manager};

use axum::http::StatusCode;
use axum::extract::State;
use axum::response::sse::{Event, KeepAlive, Sse};
use askama::Template;
use futures::{Stream,StreamExt};
use std::convert::Infallible;
use std::sync::Arc;

type HttpResult<T> = askama::Result<T,StatusCode>;


pub async fn health(State(_): State<Manager>) -> StatusCode {
    StatusCode::OK
}

pub async fn scan(State(mgr): State<Manager>) -> HttpResult<HtmlTemplate<Scan>> {
    if let Ok(result) = mgr.scan().await {
        Ok(result.to_html())
    } else {
        Err(StatusCode::INTERNAL_SERVER_ERROR)
    }
}

// pub async fn pair(State(mgr): State<Manager>, String address) -> HttpResult<HtmlTemplate<Scan>> {
//
// }

pub async fn scan_poll(State(mgr): State<Manager>) -> Sse<impl Stream<Item = Result<Event,Infallible>>> {
    let mgr = Arc::new(mgr);
    let events = mgr.discover_devices().await.unwrap();
    let events = events
        .map(move |_| mgr.clone())
        .then(async |mgr| {
            let scan = mgr.scan().await;
            let scan = if scan.is_err() {
                None
            } else {
                Some(scan.unwrap())
            }?; 

            let mut devices = scan.devices().clone();
            devices.sort_by_key(|d| -1 * d.signal_strength().unwrap_or(0));

            devices.iter().map(|d| d.to_template_struct().render())
                .filter(|device| device.is_ok())
                .map(|device| device.unwrap())
                .reduce(|acc, device| [acc, device].join("\n"))
                .map(|d| Event::default().data(d))
        })
        .filter(|s| futures::future::ready(s.is_some()))
        .map(|s| Ok(s.unwrap()));

    Sse::new(events).keep_alive(KeepAlive::default())
}
