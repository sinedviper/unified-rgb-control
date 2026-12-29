//! Wallpapers: the saved pictures and where to find new ones.

pub mod http;
pub mod library;
pub mod wallhaven;
pub mod workshop;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Sort {
    /// What fits the text best, or what is popular right now without a text.
    Best,
    Popular,
    Newest,
}

/// One page of search results.
#[derive(Debug, Clone, Serialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    /// Whether there may be another page.
    pub more: bool,
}
