use laravel::model::model;
use laravel::time::Timestamp;

/// An article written by a registered InkWell member.
///
/// `status` is intentionally a small string in this first learning release.
/// The allowed values are enforced by the feature handlers (`draft`, `published`).
#[model]
pub struct Article {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub excerpt: Option<String>,
    pub body: String,
    #[default]
    pub status: String,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
