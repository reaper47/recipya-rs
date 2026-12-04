mod error;

pub mod ai;
pub mod data;
pub mod download;
pub mod export;
pub mod language;
pub mod paper;
pub mod params;
pub mod recipe;
pub mod reports;
pub mod settings;
pub mod share;
pub mod shopping;
pub mod states;
pub mod theme;
pub mod time;
pub mod tokens;
pub mod types;
pub mod user;
pub mod view;

pub use error::{Error, Result};
pub use recipe::structs::recipe::Recipe;
pub use recipe::structs::recipe::RecipeDetails;
