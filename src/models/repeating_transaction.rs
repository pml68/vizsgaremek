use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RepeatingTransactionModel {
    id: Uuid,
    user_id: Uuid,
    title: String,
    category_id: Uuid,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    repeats_at: DateTime<Utc>,
    value: i32,
    description: Option<String>,
}
