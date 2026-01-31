use std::string::String;
use std::vec::Vec;

use askama::Template;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response, Html};

pub struct HtmlTemplate<T>(T);

impl<T> HtmlTemplate<T>
where
    T: Template
{
    pub fn new(template: T) -> Self {
        HtmlTemplate(template)
    }
}

impl<T> IntoResponse for HtmlTemplate<T>
where
    T: Template
{
    fn into_response(self) -> Response {
        match self.0.render() {
            Ok(html) => Html(html).into_response(),
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to render template. Error: {err}"),
            )
                .into_response(),
        }
    }
}

pub trait ToTemplateStruct {
    type Output;

    fn to_template_struct(&self) -> Self::Output;
}

#[derive(Template)]
#[template(path = "layout.html", blocks = ["header", "body"])]
struct Layout {
}

pub struct Device {
    id: String,
    name: String,
    status: String
}

impl Device {
    pub fn new(id: String, name: String, status: String) -> Device {
        Device {
            id,
            name,
            status
        }
    }
}

#[derive(Template)]
#[template(path = "scan.html")]
pub struct Scan {
    devices: Vec<Device>
}

impl Scan {
    pub fn new(devices: Vec<Device>) -> Self {
        Scan {
            devices
        }
    }
}

