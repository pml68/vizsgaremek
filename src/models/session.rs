use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SessionModel {
    id: Vec<u8>,
    user_id: Uuid,
    expires_at: DateTime<Utc>,
}
