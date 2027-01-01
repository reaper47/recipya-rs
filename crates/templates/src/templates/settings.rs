mod about;
mod account;
mod data;
mod general;
mod main;
mod server;
mod theme;

pub mod admin;
pub mod connections;
pub mod dialogs;
pub mod recipes;

pub use main::settings;

use config::States;

/// Stores all the settings required for rendering the settings page.
pub struct SettingsForView {
    pub states: States,
    pub email: EmailSettingsForView,
    pub azure_di_key: String,
    pub azure_di_endpoint: String,
}

/// Components for the email configuration settings.
pub struct EmailSettingsForView {
    pub email_admin: String,
    pub host: String,
    pub username: String,
    pub is_connected: bool,
}
