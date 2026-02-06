use std::string::String;
use std::vec::Vec;

use askama::Template;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response, Html};

use crate::bt;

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

    fn to_html(&self) -> HtmlTemplate<Self::Output> {
        HtmlTemplate(self.to_template_struct())
    }
}

#[derive(Template)]
#[template(path = "layout.html", blocks = ["header", "body"])]
struct Layout {
}

#[derive(Template)]
#[template(path = "device.html")]
pub struct Device {
    id: String,
    name: String,
    state: String,
    state_badge: String,
    signal_level: String
}

impl ToTemplateStruct for bt::Device {
    type Output = Device;

    fn to_template_struct(&self) -> Self::Output {
        let state_badge = match self.state() {
            bt::DeviceState::NA => "text-bg-secondary",
            bt::DeviceState::Paired => "text-bg-primary",
            bt::DeviceState::Connected => "text-bg-success",
            bt::DeviceState::Disconnected => "text-bg-secondary"
        };

        let signal_level = match self.signal_strength() {
            Some(-20..   ) => "4",
            Some(-40..-20) => "3",
            Some(-60..-40) => "2",
            Some(-80..-60) => "1",
                         _ => "0",
        };

        Device {
            id: String::from(self.id()),
            name: String::from(self.name()),
            state: String::from(self.state().name()),
            state_badge: String::from(state_badge),
            signal_level: String::from(signal_level)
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

impl ToTemplateStruct for bt::ScanResult {
    type Output = Scan;

    fn to_template_struct(&self) -> Self::Output {
        let devices = self.devices().iter().map(|d| d.to_template_struct()).collect();
        Scan::new(devices)
    }
}
